// SPDX-License-Identifier: Apache-2.0
//! The steps from a tree with no corpus to a lock, and the package they name.
//!
//! # Why the engine names a package
//!
//! [#2391] was an adopter who did what each message said and came back to the
//! start. `check` named `init` and then `resolve`. `init` named two routes and
//! no package. `resolve` failed on a directory that was not there. No message
//! gave the address or the digest of a package, so no text in the loop led out
//! of it. The record is HW-DR-0170.
//!
//! So this module names the last released `headwater/standard`: its version,
//! the address of its zip and the digest its publisher printed. It is text
//! and nothing else. No crate but `headwater-fetch` opens a socket
//! (HW-DR-0075), and a verb that prints this address fetches nothing.
//!
//! # Who moves the constants
//!
//! A release of the taxonomy moves the pins in every file of
//! `standard_pin_files` in `tools/repo/readme-fixtures.sh`, and CI is red until
//! they move. This file is on that list, so it moves with the tutorial. A
//! released engine keeps the package of its day, and that asset stays
//! published.
//!
//! # The one order
//!
//! `init`, then `vendor`, then one edit of the overlay, then `resolve`.
//! `vendor --expect` writes the digest into the declaration `init` wrote, and
//! the version over the placeholder `0.0.0`. The digest comes from the
//! reader's command, never from the artifact (HW-DR-0022).
//!
//! [#2391]: https://github.com/headwater-ai/headwater/issues/2391

use std::path::Path;

use crate::package;

/// The package `headwater init` binds a tree to when no `--package` is given.
pub const STANDARD_PACKAGE: &str = "headwater/standard";

/// The last released version of [`STANDARD_PACKAGE`].
pub const STANDARD_VERSION: &str = "5.11.0";

/// The address of the zip of [`STANDARD_VERSION`].
pub const STANDARD_LOCATION: &str = "https://github.com/headwater-ai/headwater/releases/download/taxonomy/headwater-standard/v5.11.0/headwater-standard-5.11.0.zip";

/// The digest the publisher printed for [`STANDARD_LOCATION`].
pub const STANDARD_DIGEST: &str =
    "sha256:b631c0b3fa2e242f5f9a0b0403358425578be73250c628493798b3c69d859596";

/// The version `headwater init` writes where no package is installed yet.
pub const PLACEHOLDER_VERSION: &str = "0.0.0";

/// The overlay `headwater init` writes, where the declaration names no other.
pub const OVERLAY: &str = ".headwater/overlay.yml";

/// One step that is left between a tree and a lock.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// Write the consumer declaration and the overlay. `Some` names a package
    /// other than [`STANDARD_PACKAGE`].
    Init { package: Option<String> },
    /// Install the package. `known` is true where the step can name the
    /// address and the digest of [`STANDARD_PACKAGE`], because nothing the
    /// declaration states disagrees with them.
    Vendor { package: String, known: bool },
    /// Write the version of the installed package over the one declared.
    Version { declared: String, installed: String },
    /// Give the corpus the namespace that the package leaves open.
    Namespace {
        overlay: String,
        standard: bool,
        anchored: bool,
    },
    /// Write the lock.
    Resolve,
}

impl Step {
    /// The step as one line a person can type or carry out.
    pub fn line(&self) -> String {
        match self {
            Step::Init { package: None } => "headwater init".to_string(),
            Step::Init {
                package: Some(package),
            } => format!("headwater init --package {package}"),
            Step::Vendor { known: true, .. } => vendor_command(),
            Step::Vendor { known: false, .. } => {
                "headwater taxonomy vendor <location> --expect <digest>".to_string()
            }
            Step::Version {
                declared,
                installed,
            } => format!(
                "In `{}`, change `version: {declared}` to `version: {installed}`, the version of \
                 the installed package",
                package::CONSUMER
            ),
            Step::Namespace {
                overlay,
                standard,
                anchored,
            } => {
                let place = if *anchored {
                    "above `add:`"
                } else {
                    "at the top level"
                };
                let edit = format!(
                    "add the line `namespace: ACME` {place}. Replace ACME with the prefix of your \
                     own document numbers, as in ACME-DR-0001"
                );
                if *standard {
                    format!("In `{overlay}`, {edit}")
                } else {
                    format!("If the package leaves its namespace to you: in `{overlay}`, {edit}")
                }
            }
            Step::Resolve => "headwater taxonomy resolve".to_string(),
        }
    }
}

/// The `vendor` command for the last released [`STANDARD_PACKAGE`].
pub fn vendor_command() -> String {
    format!("headwater taxonomy vendor {STANDARD_LOCATION} --expect {STANDARD_DIGEST}")
}

/// One sentence that tells a reader how to install `name`: the command where
/// the engine knows the package, and where the two values come from where it
/// does not.
pub fn install_advice(name: &str) -> String {
    if name == STANDARD_PACKAGE {
        format!("Install it with `{}`", vendor_command())
    } else {
        format!(
            "Install it with `headwater taxonomy vendor <location> --expect <digest>`. The \
             publisher of {name} prints both"
        )
    }
}

/// The steps left between the tree at `root` and a lock, in order, or `None`
/// where the declaration is there and does not read. That refusal is the
/// message a reader needs, and a step list would hide it.
pub fn left(root: &Path) -> Option<Vec<Step>> {
    if !root.join(".headwater").is_dir() {
        return Some(vec![
            Step::Init { package: None },
            Step::Vendor {
                package: STANDARD_PACKAGE.to_string(),
                known: true,
            },
            Step::Namespace {
                overlay: OVERLAY.to_string(),
                standard: true,
                anchored: true,
            },
            Step::Resolve,
        ]);
    }
    if !root.join(package::CONSUMER).exists() {
        return Some(before_init(root, STANDARD_PACKAGE));
    }
    let consumer = package::consumer(root).ok()?;
    let mut steps = Vec::new();
    match package::located(root, &consumer.package) {
        None => steps.push(Step::Vendor {
            package: consumer.package.clone(),
            known: consumer.package == STANDARD_PACKAGE
                && [PLACEHOLDER_VERSION, STANDARD_VERSION].contains(&consumer.version.as_str())
                && consumer
                    .digest
                    .as_deref()
                    .is_none_or(|digest| digest == STANDARD_DIGEST),
        }),
        Some((_, manifest)) => {
            let installed = manifest
                .get("version")
                .and_then(|node| node.value.as_scalar())
                .map(|scalar| scalar.text.clone());
            if let Some(installed) = installed.filter(|installed| *installed != consumer.version) {
                steps.push(Step::Version {
                    declared: consumer.version.clone(),
                    installed,
                });
            }
        }
    }
    let overlay = consumer.overlay.unwrap_or_else(|| OVERLAY.to_string());
    if let Some(step) = namespace(root, &overlay, consumer.package == STANDARD_PACKAGE) {
        steps.push(step);
    }
    steps.push(Step::Resolve);
    Some(steps)
}

/// The steps left where `.headwater/` is there and the declaration is not,
/// which is a tree where `vendor` ran before `init`. `package` is the one the
/// reader means to bind.
pub fn before_init(root: &Path, package: &str) -> Vec<Step> {
    let mut steps = vec![Step::Init {
        package: (package != STANDARD_PACKAGE).then(|| package.to_string()),
    }];
    if package::located(root, package).is_none() {
        steps.push(Step::Vendor {
            package: package.to_string(),
            known: package == STANDARD_PACKAGE,
        });
    }
    // `init` writes the overlay afresh, with no namespace and `add:` last.
    steps.push(Step::Namespace {
        overlay: OVERLAY.to_string(),
        standard: package == STANDARD_PACKAGE,
        anchored: true,
    });
    steps.push(Step::Resolve);
    steps
}

/// The namespace step, where the overlay reads and states no top-level
/// `namespace`. An overlay that does not read is left to the resolve, which
/// names the defect.
fn namespace(root: &Path, overlay: &str, standard: bool) -> Option<Step> {
    let loaded = crate::source::load(&root.join(overlay)).ok()?;
    let map = loaded.value.as_map()?;
    if map.get("namespace").is_some() {
        return None;
    }
    Some(Step::Namespace {
        overlay: overlay.to_string(),
        standard,
        anchored: map.get("add").is_some(),
    })
}

/// The steps as numbered lines, two spaces in, each ending in a newline. Where
/// a step downloads the package, one line follows that says what to do with
/// no network.
pub fn numbered(steps: &[Step]) -> String {
    let mut out = String::new();
    for (index, step) in steps.iter().enumerate() {
        out.push_str(&format!("  {}. {}\n", index + 1, step.line()));
    }
    if let Some(index) = steps
        .iter()
        .position(|step| matches!(step, Step::Vendor { known: true, .. }))
    {
        out.push_str(&format!(
            "Step {} downloads the package. With no network, get that zip another way, unpack \
             it outside this repository, and give `vendor` the directory in place of the \
             address\n",
            index + 1
        ));
    }
    out
}

/// The number of steps as a word that opens a sentence.
pub fn count(steps: &[Step]) -> String {
    match steps.len() {
        1 => "One step".to_string(),
        2 => "Two steps".to_string(),
        3 => "Three steps".to_string(),
        4 => "Four steps".to_string(),
        5 => "Five steps".to_string(),
        n => format!("{n} steps"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A scratch tree that a failed assertion does not leave behind (#2164).
    struct Scratch(std::path::PathBuf);

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_tree_with_no_headwater_has_four_steps_in_the_one_order() {
        let scratch = Scratch(
            std::env::temp_dir().join(format!("headwater-first-run-unit-{}", std::process::id())),
        );
        let root = &scratch.0;
        let _ = std::fs::remove_dir_all(root);
        std::fs::create_dir_all(root).expect("the tree is made");
        let steps = left(root).expect("an empty tree has steps");
        let lines: Vec<String> = steps.iter().map(Step::line).collect();
        assert_eq!(lines[0], "headwater init");
        assert_eq!(lines[1], vendor_command());
        assert!(lines[2].starts_with(
            "In `.headwater/overlay.yml`, add the line `namespace: ACME` above `add:`"
        ));
        assert_eq!(lines[3], "headwater taxonomy resolve");
        assert!(numbered(&steps).contains("Step 2 downloads the package"));
    }

    /// The constants are the pins the tutorial gives a reader, and HW-DR-0170
    /// rules that a unit test holds them equal to the `vendor` line of the
    /// tutorial. The tutorial is held to the newest tag by
    /// `standard_pin_files`, and this file is on the same list, so the two
    /// move together.
    ///
    /// The vendored copy is not the comparison. A change to the package source
    /// vendors a fresh publish of it at once, because
    /// `this_repository_passes_publish_check_on_its_own_source` holds the
    /// vendored copy to the source, and the version it vendors is not released
    /// until the tag. Until #2376 this case read the vendored release record,
    /// so no change to the source could pass both cases.
    #[test]
    fn the_constants_are_the_release_the_tutorial_vendors() {
        let tutorial = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../docs/tutorials/your-first-governed-corpus.md");
        let text = std::fs::read_to_string(&tutorial).expect("the tutorial reads");
        let lines: Vec<&str> = text
            .lines()
            .map(str::trim)
            .filter(|line| line.starts_with("headwater taxonomy vendor https://"))
            .collect();
        assert!(!lines.is_empty(), "the tutorial gives a `vendor` line");
        for line in lines {
            assert_eq!(line, vendor_command());
        }
        assert!(STANDARD_LOCATION.contains("/headwater-standard/"));
        assert_eq!(STANDARD_PACKAGE, "headwater/standard");
        assert!(STANDARD_LOCATION.contains(&format!("/v{STANDARD_VERSION}/")));
        assert!(STANDARD_LOCATION.ends_with(&format!("-{STANDARD_VERSION}.zip")));
    }
}
