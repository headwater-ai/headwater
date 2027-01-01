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
//! The engine release that follows a release of the taxonomy. The taxonomy tag
//! is pushed first, because the address and the digest exist only after it, and
//! the engine tag goes on a commit whose constants name that release. The
//! tutorial moves later: it shows the output of a published engine, so it
//! cannot name the new package before this engine is out. Group 8 of
//! `tools/repo/readme-fixtures.sh` holds the constants to the record that their
//! own tag committed, and lets them lead the pages. A released engine keeps the
//! package of its day, and that asset stays published.
//!
//! # The one order
//!
//! `init`, then `vendor`, then one edit of the declaration, then `resolve`.
//! `vendor --expect` writes the digest into the declaration `init` wrote, and
//! the version over the placeholder `0.0.0`. The digest comes from the
//! reader's command, never from the artifact (HW-DR-0022).
//!
//! [#2391]: https://github.com/headwater-ai/headwater/issues/2391

use std::path::{Path, PathBuf};

use headwater_yaml::Mapping;

use crate::namespace;
use crate::package::{self, Consumer};

/// The package `headwater init` binds a tree to when no `--package` is given.
pub const STANDARD_PACKAGE: &str = "headwater/standard";

/// The last released version of [`STANDARD_PACKAGE`].
pub const STANDARD_VERSION: &str = "6.0.0";

/// The address of the zip of [`STANDARD_VERSION`].
pub const STANDARD_LOCATION: &str = "https://github.com/headwater-ai/headwater/releases/download/taxonomy/headwater-standard/v6.0.0/headwater-standard-6.0.0.zip";

/// The digest the publisher printed for [`STANDARD_LOCATION`].
pub const STANDARD_DIGEST: &str =
    "sha256:434e328e12814d012af77c48c4d12492a93fbe319468288d0810ee59489c3a7b";

/// The version `headwater init` writes where no package is installed yet.
pub const PLACEHOLDER_VERSION: &str = "0.0.0";

/// One step that is left between a tree and a lock.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// Write the consumer declaration and the overlay. `Some` names a package
    /// other than [`STANDARD_PACKAGE`].
    Init { package: Option<String> },
    /// Install the package. `values` says where the address and the digest of
    /// the command come from.
    Vendor { package: String, values: Values },
    /// Write the version of the installed package over the one declared.
    Version { declared: String, installed: String },
    /// Write the digest that `vendor` just held the installed package to over
    /// the one declared. [`left`] never gives this step: it has the installed
    /// record alone to read a digest from, and that is a pin against itself
    /// (HW-DR-0022). `vendor` adds it from the value the reader gave.
    Digest { installed: String },
    /// Give the corpus the namespace that the package leaves open. The step
    /// edits the declaration, because every bound corpus has one and a corpus
    /// can have no overlay (#2579).
    Namespace { standard: bool },
    /// Write the lock.
    Resolve,
}

/// Where the address and the digest of a `vendor` command come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Values {
    /// The declaration states both, so the command takes no argument (#2577).
    Declared,
    /// The declaration states the location and pins no digest. The digest is
    /// the publisher's to give, so the command holds one placeholder.
    Unpinned,
    /// The engine names both, for [`STANDARD_PACKAGE`], because nothing the
    /// declaration states disagrees with them.
    Known,
    /// Neither names an address, so the publisher gives both.
    Absent,
}

impl Values {
    /// The reading of one declaration. A stated location wins over the
    /// constants of this module.
    fn of(consumer: &Consumer) -> Values {
        match (&consumer.location, &consumer.digest) {
            (Some(_), Some(_)) => Values::Declared,
            (Some(_), None) => Values::Unpinned,
            (None, digest)
                if consumer.package == STANDARD_PACKAGE
                    && [PLACEHOLDER_VERSION, STANDARD_VERSION]
                        .contains(&consumer.version.as_str())
                    && digest
                        .as_deref()
                        .is_none_or(|digest| digest == STANDARD_DIGEST) =>
            {
                Values::Known
            }
            (None, _) => Values::Absent,
        }
    }

    /// The command. It never prints a declared location: a pull request can
    /// edit that value, and a reader pastes this line into a shell.
    fn command(self) -> String {
        match self {
            Values::Declared => VENDOR.to_string(),
            Values::Unpinned => format!("{VENDOR} --expect <digest>"),
            Values::Known => vendor_command(),
            Values::Absent => format!("{VENDOR} <location> --expect <digest>"),
        }
    }
}

/// The verb with no argument, which reads the location and the digest from
/// the declaration.
pub const VENDOR: &str = "headwater taxonomy vendor";

impl Step {
    /// The step as one line a person can type or carry out.
    pub fn line(&self) -> String {
        match self {
            Step::Init { package: None } => "headwater init".to_string(),
            Step::Init {
                package: Some(package),
            } => format!("headwater init --package {package}"),
            Step::Vendor { values, .. } => values.command(),
            Step::Version {
                declared,
                installed,
            } => format!(
                "In `{}`, change `version: {declared}` to `version: {installed}`, the version of \
                 the installed package",
                package::CONSUMER
            ),
            Step::Digest { installed } => format!(
                "In `{}`, change the `digest:` line under `taxonomy:` to `digest: {installed}`, \
                 the digest of the installed package",
                package::CONSUMER
            ),
            Step::Namespace { standard } => {
                // The two spaces are part of the line: they put the key inside
                // the block that `init` writes.
                let edit = "add the line `  namespace: ACME` below `corpus:`. Replace ACME with \
                            the prefix of your own document numbers, as in ACME-DR-0001";
                let file = package::CONSUMER;
                if *standard {
                    format!("In `{file}`, {edit}")
                } else {
                    format!("If the package leaves its namespace to you: in `{file}`, {edit}")
                }
            }
            Step::Resolve => "headwater taxonomy resolve".to_string(),
        }
    }
}

/// The `vendor` command for the last released [`STANDARD_PACKAGE`].
pub fn vendor_command() -> String {
    format!("{VENDOR} {STANDARD_LOCATION} --expect {STANDARD_DIGEST}")
}

/// One sentence that tells a reader how to install `name` in the tree at
/// `root`: the command where the declaration or the engine holds its values,
/// and where the values come from where neither does.
///
/// The declaration speaks for the package it takes and for no other, so a
/// lookup of another name reads nothing from it. For that package,
/// [`Values::of`] decides here as it does in [`left`], so one message never
/// names two commands (#2598).
pub fn install_advice(root: &Path, name: &str) -> String {
    let declared = package::consumer(root)
        .ok()
        .filter(|consumer| consumer.package == name);
    let values = match &declared {
        Some(consumer) => Values::of(consumer),
        None if name == STANDARD_PACKAGE => Values::Known,
        None => Values::Absent,
    };
    let command = values.command();
    let from = match values {
        Values::Declared => format!(
            ". `{}` states its location and its digest",
            package::CONSUMER
        ),
        Values::Unpinned => format!(
            ". `{}` states its location, and the publisher of {name} prints the digest",
            package::CONSUMER
        ),
        Values::Known => String::new(),
        Values::Absent => format!(". The publisher of {name} prints both"),
    };
    format!("Install it with `{command}`{from}")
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
                values: Values::Known,
            },
            Step::Namespace { standard: true },
            Step::Resolve,
        ]);
    }
    if !root.join(package::CONSUMER).exists() {
        return Some(before_init(root, STANDARD_PACKAGE));
    }
    let consumer = package::consumer(root).ok()?;
    let mut steps = Vec::new();
    let installed = package::located(root, &consumer.package);
    match &installed {
        None => steps.push(Step::Vendor {
            package: consumer.package.clone(),
            values: Values::of(&consumer),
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
    if namespace_open(root, &consumer, installed.as_ref()) {
        steps.push(Step::Namespace {
            standard: consumer.package == STANDARD_PACKAGE,
        });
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
            values: match package {
                STANDARD_PACKAGE => Values::Known,
                _ => Values::Absent,
            },
        });
    }
    // `init` writes both files afresh, and neither states a namespace.
    steps.push(Step::Namespace {
        standard: package == STANDARD_PACKAGE,
    });
    steps.push(Step::Resolve);
    steps
}

/// Whether something waits for a corpus namespace that nothing states.
///
/// The first question is about the two files: not the declaration, and not the
/// overlay it names or holds, where it has one. An overlay file that the
/// declaration does not name is read by no resolve, so its line answers
/// nothing. An overlay that is named and does not read is left to the resolve,
/// which names the defect: the namespace may be in it.
///
/// The second is about the merged taxonomy, because an overlay can give each
/// scheme its own namespace and then nothing reads a corpus one (#2789). It is
/// asked of the merge and not of the overlay text: a bundle, or a new version
/// of the package, can bring a scheme that the overlay does not name. Where the
/// package is not installed, or the sources do not merge, the schemes are not
/// known, and the step stays. The overlay that does not read never comes this
/// far, so it gets no step.
fn namespace_open(
    root: &Path,
    consumer: &Consumer,
    installed: Option<&(PathBuf, Mapping)>,
) -> bool {
    if consumer.namespace.is_some() {
        return false;
    }
    if let Some(overlay) = &consumer.overlay {
        let silent = overlay.source(root).ok().and_then(|source| {
            let map = source.root.value.as_map()?;
            Some(map.get(namespace::KEY).is_none())
        });
        if silent != Some(true) {
            return false;
        }
    }
    let Some((directory, manifest)) = installed else {
        return true;
    };
    // `sources_at` and not `sources`, which refuses an installed version that
    // is not the declared one. That is the tree after each upgrade.
    package::sources_at(root, directory, manifest, consumer)
        .and_then(|sources| crate::resolve_corpus(&sources, consumer))
        .map_or(true, |resolution| namespace::awaited(&resolution.taxonomy))
}

/// The steps as numbered lines, two spaces in, each ending in a newline. Where
/// a step downloads the package, one line follows that says what to do with
/// no network.
pub fn numbered(steps: &[Step]) -> String {
    let mut out = String::new();
    for (index, step) in steps.iter().enumerate() {
        out.push_str(&format!("  {}. {}\n", index + 1, step.line()));
    }
    let download = steps.iter().enumerate().find_map(|(index, step)| {
        let form = match step {
            Step::Vendor {
                values: Values::Known,
                ..
            } => "in place of the address",
            // The command holds no address that a directory could replace.
            Step::Vendor {
                values: Values::Declared | Values::Unpinned,
                ..
            } => "as its argument",
            _ => return None,
        };
        Some((index + 1, form))
    });
    if let Some((number, form)) = download {
        out.push_str(&format!(
            "Step {number} downloads the package. With no network, get that zip another way, \
             unpack it outside this repository, and give `vendor` the directory {form}\n"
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
            "In `.headwater/taxonomy.yml`, add the line `  namespace: ACME` below `corpus:`"
        ));
        assert_eq!(lines[3], "headwater taxonomy resolve");
        assert!(numbered(&steps).contains("Step 2 downloads the package"));
    }

    /// The version, the address and the digest name one release, in the shape
    /// a reader can paste (HW-DR-0170).
    ///
    /// This case does not read the tutorial. The page shows the output of a
    /// published engine, so it stays one release behind between the engine tag
    /// and the pull request that moves the install text. It does not read the
    /// vendored copy either, which can be a release that nobody has tagged yet
    /// (#2376). Whether the digest is the one that the tag committed is a
    /// question for git, and group 8 of `tools/repo/readme-fixtures.sh` asks it.
    #[test]
    fn the_constants_name_one_release() {
        let digest = STANDARD_DIGEST
            .strip_prefix("sha256:")
            .expect("the digest names its algorithm");
        assert_eq!(digest.len(), 64);
        assert!(digest.bytes().all(|b| b.is_ascii_hexdigit()));
        assert!(STANDARD_LOCATION.contains("/headwater-standard/"));
        assert_eq!(STANDARD_PACKAGE, "headwater/standard");
        assert!(STANDARD_LOCATION.contains(&format!("/v{STANDARD_VERSION}/")));
        assert!(STANDARD_LOCATION.ends_with(&format!("-{STANDARD_VERSION}.zip")));
    }
}
