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
/// finds no package. The two never disagree where a location is stated.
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
            if want != &absent {
                assert!(advice.contains(&format!("`{want}`")), "{name}: {advice}");
                assert!(!advice.contains("example.invalid"), "{advice}");
                let text = first_run::numbered(&steps);
                assert!(
                    text.contains("give `vendor` the directory as its argument\n"),
                    "{text}"
                );
            }
        }
    }
    // With no location, a lookup of the package the engine knows still names
    // the command of the engine, whatever the declaration pins.
    tree.declares(first_run::STANDARD_PACKAGE, PIN);
    let advice = first_run::install_advice(&tree.0, first_run::STANDARD_PACKAGE);
    assert!(advice.contains(&first_run::vendor_command()), "{advice}");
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
