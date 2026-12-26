// SPDX-License-Identifier: Apache-2.0
//! `taxonomy.pin.diverged`: a digest pin that the vendored package no longer
//! hashes to, as an error.
//!
//! `headwater taxonomy vendor` holds a fetched artifact to the pin once, when
//! it installs it, and nothing held the installed bytes to it afterwards
//! except `headwater conformance`, which a commit hook and CI do not run
//! ([#1186](https://github.com/headwater-ai/headwater/issues/1186)). So a pin
//! edited by hand, and a vendored file edited by hand, both passed
//! `check --strict`. This rule makes the same comparison `vendor` makes, on
//! every run, through [`headwater_resolve::release::pinned`], which is the one
//! copy of it.
//!
//! It takes no declaration from the vendored bytes. The taxonomy still comes
//! from the lock alone, and the bytes are only hashed. It is silent where no
//! pin is declared, because that gap is `pin.current`'s to report and a
//! repository that takes its package from source must not go red.
//!
//! The rule is about the declaration and not about the prose of a file, so it
//! creates no instance, and it enters the findings list for the reason
//! [`crate::outside_root`] does. It is never cached: the reading is taken on
//! every run by the caller, and every member it hashed joins the read set, so
//! `headwater gate` over a later tree sees a vendored edit.

use crate::finding::{Finding, Severity};
use crate::instance::Input;
use crate::scope::Scope;
use headwater_resolve::package::{Consumer, CONSUMER};
use headwater_resolve::release;
use std::path::Path;

pub const RULE: &str = "taxonomy.pin.diverged";

/// The grain of [`RULE`]: a fact about the taxonomy's pin read against the
/// tree, so it creates no instance and accounts nothing against the census.
pub const SCOPE: Scope = Scope::taxonomy();

/// Which edition of [`findings`] reached a verdict.
///
/// Raise the rule version when a rule's behavior changes.
///
/// 2: a text member is hashed in LF form, and a pin that only the raw digest
/// of today's bytes meets passes at `Info` (#2224).
pub const VERSION: u32 = 2;

/// Empty: a front-matter schema has no instance to hold this against.
pub const EXPORTABLE_AS: crate::scope::ExportTargets = &[];

/// The pin a repository declares, and what its vendored bytes hash to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pin {
    /// The package the consumer takes, as `.headwater/taxonomy.yml` names it.
    pub package: String,
    /// The version the consumer takes.
    pub version: String,
    /// The digest of `.headwater/taxonomy.yml`'s own bytes, where it reads,
    /// because the pin is written there and a gate has to see it move.
    pub declaration: Option<String>,
    /// The package directory relative to the root, with `/` separators, where
    /// one was found.
    pub directory: Option<String>,
    /// Whether the declaration states `taxonomy.location`, so that `taxonomy
    /// vendor` with no argument installs the pinned package (#2577).
    pub located: bool,
    /// What the comparison found, and `None` where nothing is pinned.
    pub reading: Option<release::Pinned>,
}

impl Pin {
    /// Take the reading for one tree. It hashes every vendored member, so a
    /// caller takes it once per run and never caches it.
    pub fn read(root: &Path, consumer: &Consumer) -> Pin {
        let declaration = std::fs::read(root.join(CONSUMER))
            .ok()
            .map(|bytes| headwater_hash::digest(&bytes));
        let located = headwater_resolve::package::located(root, &consumer.package)
            .map(|(directory, _)| directory);
        let directory = located.as_ref().map(|directory| {
            directory
                .strip_prefix(root)
                .unwrap_or(directory)
                .components()
                .map(|part| part.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/")
        });
        let reading = consumer
            .digest
            .as_deref()
            .map(|pinned| release::pinned(located.as_deref(), pinned));
        Pin {
            package: consumer.package.clone(),
            version: consumer.version.clone(),
            declaration,
            directory,
            located: consumer.location.is_some(),
            reading,
        }
    }

    /// What this reading read, as read-set inputs: the declaration, and each
    /// vendored member under its path from the root. Sorted by path.
    pub fn inputs(&self) -> Vec<Input> {
        let mut out = Vec::new();
        if let Some(digest) = &self.declaration {
            out.push(Input::new(CONSUMER, Some(digest)));
        }
        if let (Some(directory), Some(reading)) = (&self.directory, &self.reading) {
            for member in &reading.members {
                // The digest of the file, where the member digest is over the
                // text above the record that the file holds (HW-DR-0194).
                let whole = (reading.manifest.as_ref())
                    .filter(|_| member.path == headwater_resolve::package::MANIFEST);
                out.push(Input::new(
                    format!("{directory}/{}", member.path),
                    Some(whole.unwrap_or(&member.digest)),
                ));
            }
        }
        out.sort_by(|a, b| a.path.cmp(&b.path));
        out
    }
}

/// One error where a pin is declared and the vendored bytes do not hash to it,
/// and one `Info` where only the digest an engine before #2224 computed over
/// the same bytes meets the pin.
pub fn findings(pin: Option<&Pin>) -> Vec<Finding> {
    let Some(pin) = pin else { return Vec::new() };
    if pin.reading.as_ref().is_some_and(|reading| reading.legacy) {
        return vec![Finding {
            rule: RULE,
            severity: Severity::Info,
            obligation: None,
            path: CONSUMER.to_string(),
            line: 0,
            column: 0,
            message: format!(
                "`{CONSUMER}` pins a digest of {} {} in the earlier form, which hashed each \
                 text member with its CRLF line endings kept; the vendored bytes are the \
                 pinned ones, and this engine now hashes a text member in LF form",
                pin.package, pin.version
            ),
            remediation: "pin the digest `headwater taxonomy publish` prints for these bytes now"
                .to_string(),
            patch: None,
        }];
    }
    let Some(drift) = pin
        .reading
        .as_ref()
        .and_then(|reading| reading.drift.as_ref())
    else {
        return Vec::new();
    };
    let place = match &pin.directory {
        Some(directory) => format!("the package vendored under `{directory}/`"),
        None => format!(
            "no package under `{}/`",
            headwater_resolve::package::PACKAGES
        ),
    };
    vec![Finding {
        rule: RULE,
        severity: Severity::Error,
        obligation: None,
        path: CONSUMER.to_string(),
        line: 0,
        column: 0,
        message: format!(
            "`{CONSUMER}` pins a digest of {} {}, and {place} does not hash to it: {drift}",
            pin.package, pin.version
        ),
        remediation: match (&pin.directory, pin.located) {
            // The one command for a tree whose git ignores the package area,
            // and it is complete: the declaration holds both values.
            (None, true) => format!(
                "install it with `{}`, which reads the location and the digest from `{CONSUMER}`",
                headwater_resolve::first_run::VENDOR
            ),
            _ => "re-vendor the artifact the pin names with `headwater taxonomy vendor`, \
                  or pin the digest `headwater taxonomy publish` printed for these bytes"
                .to_string(),
        },
        patch: None,
    }]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// A scratch directory that removes itself when the guard is dropped, so
    /// a case that fails an assertion leaves nothing behind (#1158).
    struct Scratch(PathBuf);

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    impl std::ops::Deref for Scratch {
        type Target = Path;
        fn deref(&self) -> &Path {
            &self.0
        }
    }

    /// A scratch package directory, keyed on the test name as well as the
    /// pid: cargo runs the cases of one target as threads of one process.
    fn package(name: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("hw-pin-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let dir = Scratch(dir);
        std::fs::create_dir_all(dir.join("doctrine")).expect("the scratch package is made");
        std::fs::write(dir.join("package.yml"), "name: acme/pkg\n").expect("manifest");
        std::fs::write(dir.join("doctrine/a.md"), "one\n").expect("member");
        dir
    }

    fn digest(dir: &Path) -> String {
        release::digest_of(&release::members(dir).expect("the members read"))
    }

    fn pin(reading: Option<release::Pinned>, directory: Option<&str>) -> Pin {
        Pin {
            package: "acme/pkg".to_string(),
            version: "1.0.0".to_string(),
            declaration: Some("sha256:decl".to_string()),
            directory: directory.map(str::to_string),
            located: false,
            reading,
        }
    }

    #[test]
    fn a_pin_the_bytes_hash_to_is_silent() {
        let dir = package("agrees");
        let reading = release::pinned(Some(&*dir), &digest(&dir));
        assert_eq!(reading.drift, None);
        assert_eq!(reading.members.len(), 2);
        assert!(findings(Some(&pin(Some(reading), Some("pkgs/p")))).is_empty());
    }

    #[test]
    fn nothing_pinned_is_silent_even_with_no_package() {
        assert!(findings(Some(&pin(None, None))).is_empty());
        assert!(findings(None).is_empty());
    }

    #[test]
    fn a_pin_with_no_package_directory_is_an_error_with_no_computed_digest() {
        let reading = release::pinned(None, "sha256:pinned");
        let drift = reading.drift.clone().expect("a pin with no bytes is drift");
        assert_eq!(drift.computed, None);
        let found = findings(Some(&pin(Some(reading), None)));
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].rule, RULE);
        assert_eq!(found[0].severity, Severity::Error);
        assert_eq!(found[0].path, CONSUMER);
        assert!(
            found[0].message.contains("sha256:pinned"),
            "{}",
            found[0].message
        );
        assert!(
            found[0].message.contains("no digest"),
            "{}",
            found[0].message
        );
    }

    /// A manifest that holds its release record is an input under the digest of
    /// the whole file, so an edit of the record moves the read set too.
    #[test]
    fn a_one_file_manifest_is_an_input_under_the_digest_of_its_file() {
        let dir = package("one-file");
        let rest: Vec<_> = release::members(&dir)
            .expect("the members read")
            .into_iter()
            .filter(|member| member.path != "package.yml")
            .collect();
        let source = "package: acme/pkg\nversion: 1.0.0\ncontents: {taxonomy: package.yml}\n";
        let (text, record) = headwater_resolve::one_file::sealed(source, &rest).expect("sealed");
        std::fs::write(dir.join("package.yml"), &text).expect("manifest");
        let input = || {
            let read = pin(
                Some(release::pinned(Some(&*dir), &record.digest)),
                Some("p"),
            );
            let found = findings(Some(&read)).len();
            let of = |path: &str| {
                let at = read.inputs().into_iter().find(|input| input.path == path);
                at.expect("the member is an input").digest
            };
            (found, of("p/package.yml"), of("p/doctrine/a.md"))
        };
        let whole = |text: &str| Some(headwater_hash::digest(text.as_bytes()));
        assert_eq!(input(), (0, whole(&text), whole("one\n")));
        let edited = format!("{text}# a note\n");
        std::fs::write(dir.join("package.yml"), &edited).expect("the edit");
        assert_eq!(input(), (1, whole(&edited), whole("one\n")));
    }

    /// A member that a clone checked out with CRLF line endings meets a pin
    /// over its LF form, with no finding (#2224).
    #[test]
    fn a_crlf_checkout_of_the_pinned_bytes_is_silent() {
        let dir = package("crlf");
        let pinned = digest(&dir);
        std::fs::write(dir.join("doctrine/a.md"), "one\r\n").expect("the CRLF checkout");
        let reading = release::pinned(Some(&*dir), &pinned);
        assert_eq!(reading.drift, None);
        assert!(!reading.legacy);
        assert!(findings(Some(&pin(Some(reading), Some("pkgs/p")))).is_empty());
    }

    /// A pin in the earlier form, over the raw bytes of a CRLF member, passes
    /// at `Info` and names the digest to pin now.
    #[test]
    fn a_pin_in_the_earlier_form_passes_at_info() {
        let dir = package("legacy");
        std::fs::write(dir.join("doctrine/a.md"), "one\r\n").expect("the CRLF member");
        let raw = release::digest_of(&[
            release::Member {
                path: "doctrine/a.md".to_string(),
                digest: headwater_hash::digest(b"one\r\n"),
            },
            release::Member {
                path: "package.yml".to_string(),
                digest: headwater_hash::digest(b"name: acme/pkg\n"),
            },
        ]);
        assert_ne!(raw, digest(&dir));
        let reading = release::pinned(Some(&*dir), &raw);
        assert_eq!(reading.drift, None);
        assert!(reading.legacy);
        let found = findings(Some(&pin(Some(reading), Some("pkgs/p"))));
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].severity, Severity::Info);
        assert!(found[0].remediation.contains("taxonomy publish"));
    }

    #[test]
    fn an_edited_member_is_an_error_that_names_both_digests() {
        let dir = package("edited");
        let pinned = digest(&dir);
        std::fs::write(dir.join("doctrine/a.md"), "two\n").expect("the hand edit");
        let computed = digest(&dir);
        let reading = release::pinned(Some(&*dir), &pinned);
        let found = findings(Some(&pin(Some(reading), Some("pkgs/p"))));
        assert_eq!(found.len(), 1);
        for needle in [pinned.as_str(), computed.as_str(), "pkgs/p/"] {
            assert!(found[0].message.contains(needle), "{}", found[0].message);
        }
        assert!(
            !found[0].remediation.contains("publisher"),
            "HW-OBL-0115: a digest never names who wrote the bytes"
        );
    }

    #[test]
    fn the_inputs_are_the_declaration_and_every_member_under_the_directory() {
        let dir = package("inputs");
        let reading = release::pinned(Some(&*dir), "sha256:other");
        let inputs = pin(Some(reading), Some("pkgs/p")).inputs();
        let paths: Vec<&str> = inputs.iter().map(|input| input.path.as_str()).collect();
        assert_eq!(
            paths,
            [CONSUMER, "pkgs/p/doctrine/a.md", "pkgs/p/package.yml"]
        );
        assert!(inputs.iter().all(|input| input.digest.is_some()));
    }

    /// The bare command answers an absent package alone. Bytes that are there
    /// and differ may be the adopter's own publish, so that remedy keeps both
    /// routes whether or not a location is declared.
    #[test]
    fn a_declared_location_moves_the_remedy_of_an_absent_package_alone() {
        let dir = package("located");
        let remedy = |directory: Option<&str>, located: bool| {
            let bytes = directory.map(|_| &*dir);
            let mut pin = pin(Some(release::pinned(bytes, "sha256:other")), directory);
            pin.located = located;
            findings(Some(&pin))[0].remediation.clone()
        };
        let bare = "install it with `headwater taxonomy vendor`, which reads the location and \
                    the digest from `.headwater/taxonomy.yml`";
        assert_eq!(remedy(None, true), bare);
        let today = remedy(None, false);
        assert!(today.starts_with("re-vendor the artifact the pin names"));
        assert_eq!(remedy(Some("pkgs/p"), true), today);
        assert_eq!(remedy(Some("pkgs/p"), false), today);
    }
}
