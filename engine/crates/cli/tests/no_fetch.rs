// SPDX-License-Identifier: Apache-2.0
//! The binary built without the `fetch` feature refuses a location (#1113).
//!
//! `--no-default-features` is a distributor's opt-out, and HW-DR-0075 states
//! what it builds: a binary that opens no network socket, whose `taxonomy vendor`
//! answers a location with one line that names the path form. Every other
//! suite runs with the default features, so this file compiles only without
//! them, and CI runs it by name:
//!
//!     cargo test -p headwater-cli --no-default-features --locked --test no_fetch
//!
//! The location names `example.invalid`, which no resolver answers, so a
//! binary that did try to fetch would fail with a transport error and not
//! with the refusal these cases read.
#![cfg(not(feature = "fetch"))]

use std::process::Command;

#[cfg(target_os = "linux")]
mod relocations;

/// A digest of the right shape. `vendor` refuses an unpinned location before
/// it reaches the fetch, so the pin is what lets the refusal under test speak.
const PIN: &str = "sha256:0000000000000000000000000000000000000000000000000000000000000000";

/// A scratch path that is removed when this value is dropped, so a test that
/// panics leaves no tree in the temporary directory (#2164).
struct Scratch(std::path::PathBuf);

impl std::ops::Deref for Scratch {
    type Target = std::path::Path;
    fn deref(&self) -> &std::path::Path {
        &self.0
    }
}

impl AsRef<std::path::Path> for Scratch {
    fn as_ref(&self) -> &std::path::Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A new empty adopter root, keyed on the case name so that two cases running
/// as threads of one process never share one.
fn scratch(case: &str) -> Scratch {
    let dir = Scratch(
        std::env::temp_dir().join(format!("headwater-no-fetch-{}-{case}", std::process::id())),
    );
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the adopter root is made");
    dir
}

/// Run `taxonomy vendor <location> --expect <PIN>` and return the exit code,
/// the standard error and whether the package area was written.
fn vendor(case: &str, location: &str) -> (Option<i32>, String, bool) {
    let root = scratch(case);
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(["taxonomy", "vendor", location, "--expect", PIN, "--root"])
        .arg(&*root)
        .output()
        .expect("the binary runs");
    let wrote = root.join(".headwater/packages").exists();
    let _ = std::fs::remove_dir_all(&root);
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
        wrote,
    )
}

fn assert_refused(case: &str, location: &str) {
    let (code, stderr, wrote) = vendor(case, location);
    assert_eq!(code, Some(1), "a location was not refused:\n{stderr}");
    assert!(
        stderr.contains("built without the `fetch` feature"),
        "the refusal does not say why:\n{stderr}"
    );
    assert!(
        stderr.contains("taxonomy vendor <dir> --expect <digest>"),
        "the refusal does not name the path form:\n{stderr}"
    );
    assert!(!wrote, "a refused vendor wrote into the package area");
}

#[test]
fn a_binary_without_the_fetch_refuses_an_https_location() {
    assert_refused("https", "https://example.invalid/x.zip");
}

/// A scheme is case-insensitive, so an upper-case `HTTP://` is a location and
/// is refused as one, not read as a directory.
#[test]
fn a_binary_without_the_fetch_refuses_an_upper_case_http_location() {
    assert_refused("upper-http", "HTTP://127.0.0.1:9/x.zip");
}

/// #2701: an argument with a scheme that is not `http` or `https` is an
/// address, and this build refuses it as the default build does. It has no
/// `headwater_fetch::shown`, so the refusal prints the scheme alone, and no
/// stream holds the user information, the query or the fragment.
#[test]
fn a_binary_without_the_fetch_refuses_another_scheme_and_prints_no_part_of_the_argument() {
    for (case, argument, scheme, absent) in [
        (
            "ftp-query",
            "ftp://h/a?sig=SEC",
            Some("ftp"),
            &["SEC", "sig", "?"][..],
        ),
        (
            "ftp-user",
            "ftp://u:PW@h/a#FRAG",
            Some("ftp"),
            &["PW", "FRAG", "@", "#"],
        ),
        (
            "s3",
            "s3://b/k?X-Amz-Signature=SEC",
            Some("s3"),
            &["SEC", "X-Amz", "?"],
        ),
        (
            "file",
            "file:///tmp/x?sig=SEC",
            Some("file"),
            &["SEC", "sig", "?"],
        ),
        (
            "mark",
            "ht\u{200f}tp://h/x?sig=SEC",
            None,
            &["SEC", "\u{200f}", "?"],
        ),
    ] {
        let root = scratch(case);
        let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
            .args(["taxonomy", "vendor", argument, "--expect", PIN, "--root"])
            .arg(&*root)
            .output()
            .expect("the binary runs");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{argument:?}:\n{stderr}");
        for part in absent.iter().chain(&["h/a", "tmp/x", "b/k", "h/x"]) {
            assert!(
                !stdout.contains(part) && !stderr.contains(part),
                "{argument:?} printed {part:?}:\n{stdout}\n{stderr}"
            );
        }
        assert!(
            stderr.contains("takes a directory or an `https://` location"),
            "the refusal does not say what `vendor` takes:\n{stderr}"
        );
        match scheme {
            Some(scheme) => assert!(
                stderr.contains(&format!("the scheme `{scheme}`")),
                "the refusal does not name the scheme of {argument:?}:\n{stderr}"
            ),
            None => assert!(
                stderr.contains("another scheme") && !stderr.contains("the scheme `"),
                "the refusal prints a scheme that is not one:\n{stderr}"
            ),
        }
        assert!(
            !stderr.contains("release.yml"),
            "{argument:?} was read as a path:\n{stderr}"
        );
        assert!(!root.join(".headwater/packages").exists());
    }
}

/// A path that opens `./` is still a path in this build, whatever follows.
#[test]
fn a_binary_without_the_fetch_still_reads_a_path_that_holds_a_scheme() {
    for (case, argument) in [("dot", "./ftp://h/a"), ("drive", "C://dir")] {
        let (code, stderr, _) = vendor(case, argument);
        assert_eq!(code, Some(1), "{argument:?}:\n{stderr}");
        assert!(
            !stderr.contains("scheme") && stderr.contains("release.yml"),
            "{argument:?} was not read as a path:\n{stderr}"
        );
    }
}

/// #2719: an address that this build reads as a path is refused where nothing
/// is at it, and no stream holds a part of it. A path that opens with `./`
/// and a path that something is at are named in full. The well-formed location
/// gets the refusal of a build without the fetch.
#[test]
fn a_binary_without_the_fetch_does_not_print_an_address_that_it_reads_as_a_path() {
    let root = scratch("not-shown");
    std::fs::create_dir(root.join("real#f")).expect("the directory is made");
    let run = |verb: &str, argument: &str| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_headwater"));
        command.current_dir(&*root);
        match verb {
            "vendor" => command.args(["taxonomy", "vendor", argument, "--expect", PIN]),
            _ => command.args(["releases", "--index", argument]),
        };
        let output = command
            .arg("--root")
            .arg(&*root)
            .output()
            .expect("the binary runs");
        assert_eq!(output.status.code(), Some(1), "{verb} {argument:?}");
        assert!(output.stdout.is_empty(), "{verb} {argument:?}");
        String::from_utf8_lossy(&output.stderr).into_owned()
    };
    for verb in ["vendor", "releases"] {
        for (argument, says) in [
            ("https:/h.test/a?sig=SEC", "Nothing opens at this argument"),
            ("ftp:/h.test/a?sig=SEC", "Nothing opens at this argument"),
            ("//h.test/a?sig=SEC", "Nothing opens at this argument"),
            ("h.test/a#SEC", "Nothing opens at this argument"),
            ("https:/u:SEC@h.test/a", "Nothing opens at this argument"),
            ("SEC@h.test/a", "Nothing opens at this argument"),
            (
                "https://h.test/a?sig=SEC",
                "built without the `fetch` feature",
            ),
        ] {
            let stderr = run(verb, argument);
            assert!(stderr.contains(says), "{verb} {argument:?}:\n{stderr}");
            for part in ["SEC", "sig", "h.test"] {
                assert!(
                    !stderr.contains(part),
                    "{verb} {argument:?} printed {part:?}:\n{stderr}"
                );
            }
        }
        for argument in ["real#f", "./no#x"] {
            let stderr = run(verb, argument);
            assert!(
                stderr.contains(argument),
                "{verb} does not name {argument:?}:\n{stderr}"
            );
        }
    }
    let stderr = run("releases", "ftp://h.test/a?sig=SEC");
    assert!(
        stderr.contains("Nothing opens at this argument") && !stderr.contains("h.test"),
        "{stderr}"
    );
}

/// A location that the declaration states is refused with the same line as one
/// that a person typed (#2577).
#[test]
fn a_binary_without_the_fetch_refuses_a_declared_location() {
    let root = scratch("declared");
    std::fs::create_dir_all(root.join(".headwater")).expect("the directory is made");
    std::fs::write(
        root.join(".headwater/taxonomy.yml"),
        format!(
            "taxonomy:\n  package: acme/x\n  version: 1.0.0\n  digest: {PIN}\n  location: \
             https://example.invalid/x.zip\ncorpus:\n  root: docs\n"
        ),
    )
    .expect("the declaration writes");
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(["taxonomy", "vendor", "--root"])
        .arg(&*root)
        .output()
        .expect("the binary runs");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(
        stderr.contains("built without the `fetch` feature")
            && stderr.contains("taxonomy vendor <dir> --expect <digest>"),
        "the refusal is not the one a typed location gets:\n{stderr}"
    );
    assert!(!root.join(".headwater/packages").exists());
}

/// #1607: `releases --index <location>` is refused in one line that names the
/// path form of its own verb, and never the form of `taxonomy vendor`. So is a
/// run with no `--index`, because the default is a location. A path is still
/// read.
#[test]
fn a_binary_without_the_fetch_refuses_an_index_location_and_still_reads_a_path() {
    for arguments in [
        &[
            "releases",
            "--index",
            "https://example.invalid/releases.json",
        ][..],
        &["releases", "--index", "HTTP://127.0.0.1:9/releases.json"],
        &["releases"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
            .args(arguments)
            .output()
            .expect("the binary runs");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{stderr}");
        assert!(output.stdout.is_empty(), "a refused run printed an answer");
        assert!(
            stderr.contains("built without the `fetch` feature"),
            "the refusal does not say why:\n{stderr}"
        );
        assert!(
            stderr.contains("headwater releases --index <path>"),
            "the refusal does not name the path form:\n{stderr}"
        );
        assert!(
            !stderr.contains("taxonomy vendor"),
            "the refusal names the remedy of another verb:\n{stderr}"
        );
    }

    let root = scratch("releases-path");
    let index = root.join("releases.json");
    std::fs::write(&index, "{\"format\": 1, \"engine\": [], \"packages\": {}}")
        .expect("the index writes");
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(["releases", "--index"])
        .arg(&index)
        .output()
        .expect("the binary runs");
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "{\n  \"format\": 1,\n  \"releases\": []\n}\n"
    );
}

/// The binary itself, and not only the two locations above: it has no path
/// that resolves a host name or opens a network socket (#1561).
///
/// The cases above hold what `vendor` says. They pass a binary that refuses a
/// location and still links a network client somewhere else, such as a
/// dependency made non-optional or a `TcpStream::connect` in another verb. This
/// case reads the dynamic relocations of the binary, which the linker writes
/// only for code that survived the link, and wants none against `socket`,
/// `connect` or `getaddrinfo`. `relocations/mod.rs` says why the symbol table
/// cannot answer this and why `socketpair` is allowed. The control, which finds
/// all three in the default binary, is in `network_boundary.rs`.
#[cfg(target_os = "linux")]
#[test]
fn a_binary_without_the_fetch_asks_the_linker_for_no_network_call() {
    let found =
        relocations::network_relocations(std::path::Path::new(env!("CARGO_BIN_EXE_headwater")));
    assert!(
        found.is_empty(),
        "the binary built without the fetch can open a network socket, because a \
         relocation names {found:?}"
    );
}
