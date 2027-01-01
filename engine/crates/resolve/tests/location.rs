// SPDX-License-Identifier: Apache-2.0
//! `taxonomy.location` of the consumer declaration: the values that
//! `package::consumer` takes, the values it refuses, and the `vendor` command
//! that each declaration gets (#2577).
//!
//! The crate under test opens no socket, so every location here is text.

use headwater_resolve::first_run::{self, Step};
use headwater_resolve::{package, render_errors};
use std::path::PathBuf;

/// A scratch tree that a failed assertion does not leave behind (#2164),
/// keyed on the case, because cargo runs the cases as threads of one process.
struct Scratch(PathBuf);

impl Scratch {
    fn new(case: &str) -> Scratch {
        let at = std::env::temp_dir().join(format!(
            "headwater-resolve-location-{}-{case}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(at.join(".headwater")).expect("the tree is made");
        Scratch(at)
    }

    /// Write a declaration of `package` with `lines` under `taxonomy:`.
    fn declares(&self, package: &str, lines: &str) {
        std::fs::write(
            self.0.join(package::CONSUMER),
            format!(
                "taxonomy:\n  package: {package}\n  version: 1.0.0\n{lines}corpus:\n  root: docs\n"
            ),
        )
        .expect("the declaration writes");
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const PIN: &str = "  digest: sha256:00\n";
const PLACE: &str = "  location: https://example.invalid/x.zip\n";

#[test]
fn a_location_is_read_as_written() {
    let tree = Scratch::new("read");
    for value in [
        "https://example.invalid/x.zip",
        "HTTPS://Example.invalid:8443/a/x.zip?v=1#top",
        "http://127.0.0.1:9/x.zip",
        "http://[::1]:9/x.zip",
        // An `@` past the authority is a character of the path or the query.
        "https://example.invalid/pkg@1.0.0/x.zip?by=a@b",
        "https://example.invalid?by=a@b",
        "https://example.invalid#a@b",
    ] {
        tree.declares("acme/x", &format!("  location: \"{value}\"\n"));
        let consumer = package::consumer(&tree.0)
            .unwrap_or_else(|errors| panic!("{value}: {}", render_errors(&errors)));
        assert_eq!(consumer.location.as_deref(), Some(value));
    }
    tree.declares("acme/x", "");
    let consumer = package::consumer(&tree.0).expect("the key is optional");
    assert_eq!(consumer.location, None);
}

/// Each refusal names the key and says why, and none repeats the value.
#[test]
fn a_value_that_is_no_location_is_refused_by_key_and_never_repeated() {
    let tree = Scratch::new("refused");
    for (value, why) in [
        ("[https://SECRET.invalid/x.zip]", "is not one value"),
        ("{at: https://SECRET.invalid/x.zip}", "is not one value"),
        ("\"\"", "does not begin with `https://`"),
        ("../SECRET/release", "does not begin with `https://`"),
        ("/SECRET/release", "does not begin with `https://`"),
        ("file:///SECRET/x.zip", "does not begin with `https://`"),
        ("ftp://u:SECRET@h/x.zip", "does not begin with `https://`"),
        (
            "https:/SECRET.invalid/x.zip",
            "does not begin with `https://`",
        ),
        ("https://user:SECRET@h/x.zip", "user information"),
        ("HTTP://SECRET@127.0.0.1/x.zip", "user information"),
        ("'https://h:1\\@SECRET/x.zip'", "user information"),
        ("https://", "names no host"),
        ("https:///SECRET.zip", "names no host"),
        ("https://:443/SECRET.zip", "names no host"),
        ("https://h/SECRET .zip", "a space or a control character"),
        (
            "\" https://h/SECRET.zip\"",
            "a space or a control character",
        ),
        (
            "\"https://h/SECRET.zip\\n\"",
            "a space or a control character",
        ),
        (
            "\"https://h/\\u0085SECRET.zip\"",
            "a space or a control character",
        ),
        (
            "\"https://h/\\eSECRET.zip\"",
            "a space or a control character",
        ),
    ] {
        tree.declares("acme/x", &format!("  location: {value}\n"));
        let message = render_errors(
            &package::consumer(&tree.0).expect_err(&format!("{value} was taken as a location")),
        );
        assert!(
            message.contains("`taxonomy.location`") && message.contains(why),
            "{value} wants `{why}`: {message}"
        );
        assert!(!message.contains("SECRET"), "{value}: {message}");
    }
}

/// The command of each declaration, from the step list and from a lookup that
/// finds no package. The two never disagree where the declaration takes the
/// package, with a location or with none (#2598).
#[test]
fn a_declared_location_gives_the_command_with_the_fewest_placeholders() {
    let tree = Scratch::new("command");
    let bare = "headwater taxonomy vendor".to_string();
    let unpinned = "headwater taxonomy vendor --expect <digest>".to_string();
    let absent = "headwater taxonomy vendor <location> --expect <digest>".to_string();
    // The declared location wins over the constants of the engine, so the
    // package the engine knows gets the same two commands.
    for name in ["acme/x", first_run::STANDARD_PACKAGE] {
        for (lines, want) in [
            (format!("{PIN}{PLACE}"), &bare),
            (PLACE.to_string(), &unpinned),
            (PIN.to_string(), &absent),
        ] {
            tree.declares(name, &lines);
            let steps = first_run::left(&tree.0).expect("the declaration reads");
            assert_eq!(&steps[0].line(), want, "{name} with {lines}");
            let advice = first_run::install_advice(&tree.0, name);
            assert!(advice.contains(&format!("`{want}`")), "{name}: {advice}");
            if want != &absent {
                assert!(!advice.contains("example.invalid"), "{advice}");
                let text = first_run::numbered(&steps);
                assert!(
                    text.contains("give `vendor` the directory as its argument\n"),
                    "{text}"
                );
            }
        }
    }
    // The declaration speaks for its own package alone.
    tree.declares("acme/x", &format!("{PIN}{PLACE}"));
    let advice = first_run::install_advice(&tree.0, "acme/other");
    assert!(advice.contains(&absent), "{advice}");
    let known = Step::Vendor {
        package: first_run::STANDARD_PACKAGE.to_string(),
        values: first_run::Values::Known,
    };
    assert!(
        first_run::install_advice(&tree.0, first_run::STANDARD_PACKAGE).contains(&known.line())
    );
}

/// With no location, the declared version decides whether the engine gives
/// its own command (HW-DR-0170). The engine knows the address of one release.
/// So the placeholder of `init` and the version of that release get the
/// command, and an earlier release gets none: the address and the digest of
/// that release are the publisher's to give (#2654).
#[test]
fn with_no_location_only_the_version_the_engine_names_gets_its_command() {
    let tree = Scratch::new("version");
    let declares = |version: &str| {
        std::fs::write(
            tree.0.join(package::CONSUMER),
            format!(
                "taxonomy:\n  package: {}\n  version: {version}\ncorpus:\n  root: docs\n",
                first_run::STANDARD_PACKAGE
            ),
        )
        .expect("the declaration writes");
        let steps = first_run::left(&tree.0).expect("the declaration reads");
        steps[0].line()
    };
    let absent = "headwater taxonomy vendor <location> --expect <digest>";
    assert_eq!(
        declares(first_run::STANDARD_VERSION),
        first_run::vendor_command()
    );
    assert_eq!(
        declares(first_run::PLACEHOLDER_VERSION),
        first_run::vendor_command()
    );
    // 5.12.0 was the release before the one the engine names.
    assert_ne!(first_run::STANDARD_VERSION, "5.12.0");
    assert_eq!(declares("5.12.0"), absent);
}

/// With no location, the advice of a failed lookup and the step list name one
/// command for each declared version and digest (#2598). The engine gives its
/// own address and digest only where neither value names another release.
#[test]
fn with_no_location_the_advice_names_the_command_of_the_step_list() {
    let tree = Scratch::new("advice");
    let name = first_run::STANDARD_PACKAGE;
    let absent = "headwater taxonomy vendor <location> --expect <digest>";
    let another = "5.12.0";
    assert_ne!(first_run::STANDARD_VERSION, another);
    let known = format!("  digest: {}\n", first_run::STANDARD_DIGEST);
    for (version, version_known) in [
        (first_run::STANDARD_VERSION, true),
        (first_run::PLACEHOLDER_VERSION, true),
        (another, false),
    ] {
        for (digest, digest_known) in [("", true), (known.as_str(), true), (PIN, false)] {
            std::fs::write(
                tree.0.join(package::CONSUMER),
                format!(
                    "taxonomy:\n  package: {name}\n  version: {version}\n{digest}corpus:\n  root: docs\n"
                ),
            )
            .expect("the declaration writes");
            let case = format!("version {version}, digest `{}`", digest.trim());
            let advice = first_run::install_advice(&tree.0, name);
            let steps = first_run::left(&tree.0).expect("the declaration reads");
            assert!(
                advice.contains(&format!("`{}`", steps[0].line())),
                "{case}: the advice and the step list differ: {advice}"
            );
            if version_known && digest_known {
                assert!(
                    advice.contains(&format!("`{}`", first_run::vendor_command())),
                    "{case}: {advice}"
                );
            } else {
                assert!(advice.contains(&format!("`{absent}`")), "{case}: {advice}");
                assert!(
                    !advice.contains(first_run::STANDARD_LOCATION)
                        && !advice.contains(first_run::STANDARD_DIGEST),
                    "{case}: {advice}"
                );
            }
        }
    }
}

/// The `delivered` block of the declaration is read with the rest of it, and
/// each entry says whether a package of its name is installed (#2557). An
/// entry whose package is absent is read and not refused here, because
/// `taxonomy vendor` reads the declaration before it installs one.
#[test]
fn a_delivered_entry_says_whether_its_package_is_installed() {
    let tree = Scratch::new("delivered");
    let block = "delivered:\n  - path: a/one.md\n    by: acme/hub\n  - path: a/two.md\n    by: acme/absent\n";
    let declare = || {
        std::fs::write(
            tree.0.join(package::CONSUMER),
            format!(
                "taxonomy:\n  package: acme/x\n  version: 1.0.0\ncorpus:\n  root: docs\n{block}"
            ),
        )
        .expect("the declaration writes");
    };
    let read = || -> Vec<(String, bool)> {
        package::consumer(&tree.0)
            .unwrap_or_else(|errors| panic!("{}", render_errors(&errors)))
            .delivered
            .into_iter()
            .map(|one| (one.by, one.installed))
            .collect()
    };
    declare();
    assert!(!package::installed(&tree.0, "acme/hub"));
    assert_eq!(
        read(),
        [
            ("acme/hub".to_string(), false),
            ("acme/absent".to_string(), false)
        ],
        "with no package directory, no entry is installed"
    );

    // The name is the one the manifest declares, and not the directory's.
    let held = tree.0.join(package::PACKAGES).join("acme-absent");
    std::fs::create_dir_all(&held).expect("the package directory is made");
    std::fs::write(
        held.join(package::MANIFEST),
        "package: acme/hub\nversion: 1.0.0\n",
    )
    .expect("the manifest writes");
    assert!(package::installed(&tree.0, "acme/hub"));
    assert!(!package::installed(&tree.0, "acme/absent"));
    assert!(!package::installed(&tree.0, "acme-absent"));
    assert_eq!(
        read(),
        [
            ("acme/hub".to_string(), true),
            ("acme/absent".to_string(), false)
        ]
    );

    // A block that does not read refuses the declaration, and names the file.
    std::fs::write(
        tree.0.join(package::CONSUMER),
        "taxonomy:\n  package: acme/x\n  version: 1.0.0\ncorpus:\n  root: docs\ndelivered: true\n",
    )
    .expect("the declaration writes");
    let refused = render_errors(&package::consumer(&tree.0).expect_err("the block is refused"));
    assert!(
        refused.contains(package::CONSUMER) && refused.contains("`delivered` is a list"),
        "{refused}"
    );
}

/// The namespace step is left where a scheme of the installed package is open,
/// and not where the overlay answers each one (#2789). The declared version is
/// not the installed one, as after an upgrade.
#[test]
fn the_namespace_step_is_left_where_a_scheme_of_the_installed_package_is_open() {
    let tree = Scratch::new("namespace-step");
    let package = tree.0.join(package::PACKAGES).join("acme-fixture");
    std::fs::create_dir_all(&package).expect("the package is made");
    for (file, text) in [
        (
            "package.yml",
            "package: acme/fixture\nversion: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n",
        ),
        (
            "taxonomy.yml",
            include_str!("../fixtures/validate/a-scheme-that-names-nobody/base.yml"),
        ),
    ] {
        std::fs::write(package.join(file), text).expect("the package writes");
    }
    std::fs::write(
        tree.0.join(package::CONSUMER),
        "taxonomy:\n  package: acme/fixture\n  version: 0.9.0\n  overlay: \
         .headwater/overlay.yml\ncorpus:\n  root: docs\n",
    )
    .expect("the declaration writes");
    for (overlay, asks) in [
        ("add: {}\n", true),
        ("add:\n  identifier_schemes.open_id.namespace: OWN\n", false),
        ("namespace: ACME\n", false),
        ("- add\n", false),
    ] {
        std::fs::write(tree.0.join(".headwater/overlay.yml"), overlay).expect("the overlay writes");
        let mut expected = vec![Step::Version {
            declared: "0.9.0".to_string(),
            installed: "1.0.0".to_string(),
        }];
        expected.extend(asks.then_some(Step::Namespace { standard: false }));
        expected.push(Step::Resolve);
        assert_eq!(first_run::left(&tree.0), Some(expected), "{overlay}");
    }
}
