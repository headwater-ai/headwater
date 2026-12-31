// SPDX-License-Identifier: Apache-2.0
//! What `init` and `vendor` write into the consumer declaration, and the steps
//! each one prints after it.
//!
//! # The edits
//!
//! `vendor --expect` writes the digest the caller supplied into the declaration
//! where none is declared, after the install (#1063). Where the declaration names the package it
//! just installed at the placeholder version `0.0.0`, it also writes the
//! installed version over that value (#2391). It touches no other version. The
//! digest already fixes the version, so this asks for no new trust.
//!
//! Both are one-line edits of the text. The file is not re-serialized, so every
//! comment and every key keeps its bytes. The result is read back through the
//! parser every verb reads it with, and a result that does not declare what
//! was written puts the original bytes back and refuses.
//!
//! # The steps
//!
//! Each verb prints the steps that are left for the tree, read off the tree by
//! [`headwater_resolve::first_run::left`], so that the steps one verb prints
//! and the steps the next verb prints are one list (HW-DR-0170). `vendor` adds
//! the one step that function cannot know, the `digest:` line (#2820).

use std::path::Path;

use headwater_resolve::first_run;
use headwater_resolve::package::{CONSUMER, LOCATION};

/// The commented line `init` writes where the vendor route puts its pin, less
/// its indentation. `init.rs` holds the declaration byte for byte, and
/// `vendor_with_expect_writes_the_pin_the_next_run_reads` fails where the two
/// drift, because the placeholder would then survive beside the pin.
pub const INIT_DIGEST_PLACEHOLDER: &str = "# digest: sha256:<the digest the publisher printed>";

/// Write the pin, the version, or both into the declaration under `root`, as
/// one edit with one read-back.
///
/// # Errors
///
/// A reason, where the file does not read, where its `taxonomy:` block is not
/// a block of keys on their own lines, or where the edited file does not read
/// back with what was written. In the last case the original bytes are back
/// on disk.
pub fn record(root: &Path, digest: Option<&str>, version: Option<&str>) -> Result<(), String> {
    let path = root.join(CONSUMER);
    let original = std::fs::read_to_string(&path).map_err(|error| error.to_string())?;
    let mut edited = original.clone();
    if let Some(digest) = digest {
        edited = with_pin(&edited, digest).ok_or_else(|| {
            "no block `taxonomy:` with keys on their own lines is there".to_string()
        })?;
    }
    if let Some(version) = version {
        edited = with_version(&edited, version).ok_or_else(|| {
            format!(
                "no line `version: {}` of the block `taxonomy:` is there",
                first_run::PLACEHOLDER_VERSION
            )
        })?;
    }
    std::fs::write(&path, &edited).map_err(|error| error.to_string())?;
    let read_back = headwater_resolve::package::consumer(root).ok();
    let holds = read_back.is_some_and(|consumer| {
        digest.is_none_or(|digest| consumer.digest.as_deref() == Some(digest))
            && version.is_none_or(|version| consumer.version == version)
    });
    if holds {
        return Ok(());
    }
    std::fs::write(&path, &original).map_err(|error| error.to_string())?;
    Err("the edited file did not read back with what was written, so it was restored".to_string())
}

/// The lines of the `taxonomy:` block of `text`, as the index of its header,
/// the end of the block, and the indentation of its keys.
fn block<'a>(lines: &[&'a str]) -> Option<(usize, usize, &'a str)> {
    let start = lines
        .iter()
        .position(|line| line.trim_end() == "taxonomy:")?;
    // The block ends at the next line at column zero that is not a comment.
    let end = lines[start + 1..]
        .iter()
        .position(|line| {
            let first = line.chars().next();
            !matches!(first, None | Some(' ' | '\t' | '#' | '\n' | '\r'))
        })
        .map_or(lines.len(), |offset| start + 1 + offset);
    let first_key = lines[start + 1..end].iter().find(|line| is_key(line))?;
    let indent = &first_key[..first_key.len() - first_key.trim_start().len()];
    Some((start, end, indent))
}

fn is_key(line: &str) -> bool {
    let trimmed = line.trim_start();
    line.starts_with(' ') && !trimmed.starts_with('#') && trimmed.contains(':')
}

/// The declaration text with one `digest:` line in its `taxonomy:` block, or
/// `None` where that block is not a block of keys on their own lines.
pub fn with_pin(text: &str, digest: &str) -> Option<String> {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let (start, end, indent) = block(&lines)?;
    let block = &lines[start + 1..end];
    // A sibling key sits at exactly this indentation; a deeper line is a value.
    let is_key = |line: &str| {
        is_key(line) && line.starts_with(indent) && !line[indent.len()..].starts_with([' ', '\t'])
    };
    let pin = format!("{indent}digest: {digest}\n");

    let mut out: Vec<String> = lines.iter().map(|line| (*line).to_string()).collect();
    // Only the placeholder `init` wrote, at the indentation of the sibling
    // keys, is this verb's to replace. Any other comment is the adopter's, and
    // it keeps its bytes whatever it says.
    let placeholder = block.iter().position(|line| {
        line.strip_prefix(indent)
            .is_some_and(|rest| rest.trim_end() == INIT_DIGEST_PLACEHOLDER)
    });
    if let Some(offset) = placeholder {
        out[start + 1 + offset] = pin;
    } else {
        let key = block
            .iter()
            .position(|line| is_key(line) && line[indent.len()..].starts_with("version:"))
            .or_else(|| block.iter().rposition(|line| is_key(line)))?;
        // Past every line that continues the value of that key, so the pin
        // never lands inside a multi-line scalar or a nested block.
        let deeper = |line: &str| {
            line.trim() != ""
                && line
                    .strip_prefix(indent)
                    .is_some_and(|rest| rest.starts_with([' ', '\t']))
        };
        let after = key
            + block[key + 1..]
                .iter()
                .take_while(|line| deeper(line))
                .count();
        let at = start + 1 + after;
        if !out[at].ends_with('\n') {
            out[at].push('\n');
        }
        out.insert(at + 1, pin);
    }
    Some(out.concat())
}

/// The declaration text with `version: 0.0.0` in its `taxonomy:` block
/// replaced by `version: <version>`, or `None` where no sibling key of that
/// block says exactly that. The line keeps its indentation and its line
/// ending, and no other byte moves.
pub fn with_version(text: &str, version: &str) -> Option<String> {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let (start, end, indent) = block(&lines)?;
    let placeholder = format!("version: {}", first_run::PLACEHOLDER_VERSION);
    let offset = lines[start + 1..end].iter().position(|line| {
        line.strip_prefix(indent)
            .is_some_and(|rest| !rest.starts_with([' ', '\t']) && rest.trim_end() == placeholder)
    })?;
    let at = start + 1 + offset;
    let ending = &lines[at][lines[at].trim_end_matches(['\n', '\r']).len()..];
    let mut out: Vec<String> = lines.iter().map(|line| (*line).to_string()).collect();
    out[at] = format!("{indent}version: {version}{ending}");
    Some(out.concat())
}

/// The steps that are left, as a heading line and the numbered lines, or the
/// one sentence where the resolve alone is left.
pub fn left_text(steps: &[first_run::Step]) -> String {
    if steps == [first_run::Step::Resolve] {
        return "Run `headwater taxonomy resolve` to write the lock.\n".to_string();
    }
    format!(
        "{} {} left:\n{}",
        first_run::count(steps),
        if steps.len() == 1 { "is" } else { "are" },
        first_run::numbered(steps)
    )
}

/// What `init` prints after it wrote both files: the pin that is missing where
/// a package is already installed, and the steps that are left.
pub fn after_init(root: &Path, package: &str, installed: bool) -> String {
    let mut out = String::new();
    if installed {
        // `init` never writes this digest. A package copied by hand carries
        // the same record, so the value is the reader's to compare with what
        // the publisher printed, and theirs to commit (HW-DR-0022).
        let digest = headwater_resolve::package::located(root, package)
            .and_then(|(directory, _)| headwater_resolve::release::at(&directory).ok())
            .map(|record| record.digest);
        if let Some(digest) = digest {
            out.push_str(&format!(
                "\nNothing is pinned. Add this line under `taxonomy:` in {CONSUMER}, and compare \
                 it with the digest the publisher printed:\n  digest: {digest}\n"
            ));
        }
    }
    match first_run::left(root) {
        Some(steps) => {
            out.push('\n');
            out.push_str(&left_text(&steps));
            if !installed {
                out.push_str(
                    "A package directory copied into `.headwater/packages/` takes the place of \
                     the `vendor` step. Then write the version it declares over \
                     `version: 0.0.0`.\n",
                );
            }
        }
        None => out.push_str("\nRun `headwater taxonomy resolve`.\n"),
    }
    out.push_str(
        "Then answer the questions in .headwater/overlay.yml, and run `headwater infer`.\n",
    );
    out
}

/// What `vendor` prints after it installed `package`: the steps that are
/// left, read off the tree after any edit it made, and the digest step where
/// the declared pin of `package` is not `expect` (#2820). A pin belongs to the
/// declared package, so another package gets no such step.
pub fn after_vendor(root: &Path, package: &str, expect: Option<&str>) -> String {
    if !root.join(CONSUMER).exists() {
        let steps = first_run::before_init(root, package);
        return format!(
            "\n{CONSUMER} is not there yet, so nothing was pinned. {}",
            left_text(&steps)
        );
    }
    match first_run::left(root) {
        Some(mut steps) => {
            let differs = headwater_resolve::package::consumer(root)
                .ok()
                .filter(|consumer| consumer.package == package)
                .and_then(|consumer| consumer.digest)
                .zip(expect)
                .filter(|(declared, expected)| declared != expected);
            if let Some((_, expected)) = differs {
                // After the version, and before every other step.
                let at = steps
                    .iter()
                    .take_while(|step| matches!(step, first_run::Step::Version { .. }))
                    .count();
                let installed = expected.to_string();
                steps.insert(at, first_run::Step::Digest { installed });
            }
            format!("\n{}", left_text(&steps))
        }
        None => {
            let pin = expect.map_or(String::new(), |expected| {
                format!(" Write `digest: {expected}` under `taxonomy:` there.")
            });
            format!(
                "\n{CONSUMER} does not read as a consumer declaration, so nothing was written \
                 there.{pin} Correct it, then run `headwater taxonomy resolve`.\n"
            )
        }
    }
}

/// The line a failed fetch adds: the same package as a directory works, and
/// the digest is checked the same way.
pub const OFFLINE: &str = "With no network, get the zip another way, unpack it outside this \
                           repository, and give `vendor` the directory in place of the address. \
                           The digest is checked the same way";

/// What `vendor` says where neither the command line nor the declaration
/// gives a digest.
pub const NO_PIN: &str =
    "nothing pins this artifact. A digest the engine took from the artifact in front of it is a \
     pin against itself, so this refuses rather than records what it received. Write the \
     publisher's digest as `taxonomy.digest` in `.headwater/taxonomy.yml`, or pass it with \
     `--expect`";

/// What `vendor` adds below the resolver's own text, where an argument names
/// the artifact, nothing gives a digest, and the declaration is there and
/// does not read (#2595).
///
/// Whether such a declaration states a pin is not known, which is not the
/// case [`NO_PIN`] is for. The resolver's text names the file and the key, and
/// never a value, because a value can hold a secret.
pub const UNREAD_PIN: &str =
    "No key of a declaration that does not read is read, its pin included. Correct the \
     declaration, or pass the publisher's digest with `--expect`\n";

/// What `vendor` says where nothing names an artifact.
#[must_use]
pub fn no_location() -> String {
    format!(
        "`taxonomy vendor` takes the path of an artifact somebody already fetched, or the \
         https:// location of a published artifact zip. With no argument it reads the location \
         from `{LOCATION}` in `{CONSUMER}`, and no location is there"
    )
}

/// The refusal for `--expect` over a declared location whose artifact is of
/// another package than the declaration names, or `None` where the two agree.
///
/// **`vendor` asks this before it installs, and writes nothing where it
/// answers** (#2595). A digest that the declaration states says that this
/// repository wants these bytes, so for that digest the artifact is installed
/// and [`installed_other`] is the message. A digest from the command line says
/// only what the caller typed. Before #2595 the run installed the package and
/// wrote that digest into the declaration, and then exited 1.
///
/// [`headwater_resolve::release::verify`] reads the artifact and writes
/// nothing. Where it refuses, this answers `None`, and
/// [`headwater_resolve::package::vendor`] prints that refusal, so that no
/// message has two forms.
#[must_use]
pub fn other_package(declared: &str, artifact: &Path, pinned: &str) -> Option<String> {
    let release = headwater_resolve::release::verify(artifact, pinned).ok()?;
    (release.package != declared).then(|| {
        format!(
            "`{CONSUMER}` names {declared} at `taxonomy.package`, and the artifact at its \
             `{LOCATION}` is {}. `--expect` gave the digest, and the declaration does not ask \
             for that package, so this run wrote nothing. Correct the key that is wrong",
            release.package
        )
    })
}

/// What `vendor` says after it installed the declared pin's artifact, where
/// that artifact is of another package than the declaration names.
#[must_use]
pub fn installed_other(declared: &str, installed: &str) -> String {
    format!(
        "`{CONSUMER}` names {declared} at `taxonomy.package`, and the artifact at its \
         `{LOCATION}` is {installed}. The artifact is installed. Correct the key that is wrong"
    )
}

/// What `vendor` says where the package is installed and [`record`] refused.
#[must_use]
pub fn not_edited(reason: &str, pin: Option<&str>, version: Option<&str>) -> String {
    let mut lines = Vec::new();
    lines.extend(pin.map(|pin| format!("`digest: {pin}`")));
    lines.extend(version.map(|version| format!("`version: {version}`")));
    format!(
        "the package is installed, and {CONSUMER} was not edited: {reason}. Write {} under \
         `taxonomy:` there by hand",
        lines.join(" and ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const DECLARATION: &str = "taxonomy:\n  package: headwater/standard\n  version: 0.0.0\n  bundles: []\nengine: \">=0.11 <0.12\"\n";

    #[test]
    fn the_placeholder_becomes_the_version_and_no_other_byte_moves() {
        assert_eq!(
            with_version(DECLARATION, "5.10.1").as_deref(),
            Some(
                DECLARATION
                    .replace("version: 0.0.0", "version: 5.10.1")
                    .as_str()
            )
        );
    }

    #[test]
    fn a_carriage_return_stays_on_the_line() {
        let crlf = DECLARATION.replace('\n', "\r\n");
        assert_eq!(
            with_version(&crlf, "5.10.1").as_deref(),
            Some(crlf.replace("version: 0.0.0", "version: 5.10.1").as_str())
        );
    }

    #[test]
    fn only_the_placeholder_at_the_level_of_the_keys_is_written() {
        for text in [
            DECLARATION.replace("version: 0.0.0", "version: 1.2.3"),
            DECLARATION.replace("version: 0.0.0", "version: \"0.0.0\""),
            DECLARATION.replace("version: 0.0.0", "version: 0.0.0 # pinned later"),
            DECLARATION.replace(
                "  version: 0.0.0\n",
                "  version: 1.2.3\n  bundle:\n    version: 0.0.0\n",
            ),
            "version: 0.0.0\ntaxonomy:\n  package: a/b\n".to_string(),
        ] {
            assert_eq!(with_version(&text, "5.10.1"), None, "{text}");
        }
    }
}
