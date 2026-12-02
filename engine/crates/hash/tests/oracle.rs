// SPDX-License-Identifier: Apache-2.0
//! This implementation of SHA-256 against one that nobody here wrote.
//!
//! # Why this file exists
//!
//! The module doc of this crate argues that SHA-256 is a fixed function of
//! about eighty lines, and that writing it beat six transitive crates. It also
//! named the one digest that would deserve a vetted implementation: the package
//! digest of a fetched artifact, which is a supply-chain check rather than an
//! integrity mark inside a repository that already holds the bytes.
//!
//! That digest exists now, in `headwater_resolve::release`, and it reuses this
//! function. [Q22](../../../../docs/spec/decisions.md#q22--the-integrity-posture-of-a-published-package)
//! is where the reuse was decided, and the argument turns on what a dependency
//! would have bought. It would buy a correct implementation, and it would buy no
//! authentication at all, because the check gets its strength from a pin that a
//! person committed rather than from who wrote the compression function.
//!
//! So the risk a dependency answers is an implementation defect, and this file
//! is the evidence that answers it instead. The published FIPS 180-4 vectors in
//! `src/lib.rs` hold the function against the standard. This holds it against a
//! second implementation, over bytes that no vector anticipated.
//!
//! # Skipping, and what turns a skip into a failure
//!
//! `sha256sum` is coreutils, and it is absent from some minimal images. Absent,
//! this skips with a printed note, on the terms the two stock-validator
//! differentials already take. Set `HEADWATER_SHA256_ORACLE` and the skip
//! becomes a failure. Continuous integration sets it, so the cross-check cannot
//! go quiet by losing a dependency.

use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

/// One number for each call of [`oracle`] in this process.
static CALLS: AtomicUsize = AtomicUsize::new(0);

/// What `sha256sum` makes of some bytes, or why it could not be asked.
///
/// The subject file is keyed on the process and on the call. Cargo runs the
/// cases of this file as threads of one process, so a file keyed on the
/// process alone is a file one case removes while another case hashes it
/// (HW-OBL-0133).
fn oracle(bytes: &[u8]) -> Result<String, String> {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("oracle");
    std::fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
    let call = CALLS.fetch_add(1, Ordering::Relaxed);
    let path = dir.join(format!("subject-{}-{call}", std::process::id()));
    std::fs::write(&path, bytes).map_err(|error| error.to_string())?;

    let ran = Command::new("sha256sum")
        .arg(&path)
        .output()
        .map_err(|error| format!("sha256sum did not run: {error}"))?;
    let _ = std::fs::remove_file(&path);
    if !ran.status.success() {
        return Err(format!(
            "sha256sum exited {}: {}",
            ran.status,
            String::from_utf8_lossy(&ran.stderr)
        ));
    }
    let text = String::from_utf8_lossy(&ran.stdout).to_string();
    text.split_whitespace()
        .next()
        .map(str::to_string)
        .ok_or_else(|| format!("sha256sum wrote nothing this reads: {text}"))
}

/// The subjects. The first four are the shapes a package artifact carries: a
/// manifest, a member list of the form the release digest is taken over, bytes
/// that are not text, and the empty file. The rest walk the block boundary,
/// which is where a padding defect that no fixed vector meets would hide.
fn subjects() -> Vec<(String, Vec<u8>)> {
    let mut out = vec![
        (
            "a manifest".to_string(),
            b"package: acme/fixture\nversion: 1.0.0\nrequires_engine: \">=0.1 <2\"\n".to_vec(),
        ),
        (
            "a member list".to_string(),
            b"bundles/extra/bundle.yml\tsha256:00\npackage.yml\tsha256:01\n".to_vec(),
        ),
        ("bytes that are not text".to_string(), (0u8..=255).collect()),
        ("the empty file".to_string(), Vec::new()),
    ];
    for length in [1usize, 54, 55, 56, 57, 63, 64, 65, 119, 120, 128, 1000] {
        out.push((
            format!("{length} bytes"),
            (0..length).map(|index| (index % 251) as u8).collect(),
        ));
    }
    out
}

/// Every subject hashes to the same sixty-four digits under both
/// implementations.
#[cfg_attr(
    windows,
    ignore = "windows oracle: the second implementation prefixes a `\\` to its digest, as `sha256sum` does for a name that holds a `\\`"
)]
#[test]
fn a_second_implementation_agrees_on_every_subject() {
    let subjects = subjects();
    assert!(
        subjects.len() >= 16,
        "a cross-check over a handful of subjects is a cross-check that proves a handful"
    );
    agree(&subjects);
}

/// Subjects of many blocks hash to the same digits under both
/// implementations.
///
/// The case above stops at 1000 bytes, which is sixteen blocks. These run to
/// a quarter of a megabyte, where a defect in the length field of the padding
/// would show. The case is also the second caller of [`oracle`] in this
/// process, which is what keys its file on the call as well as the process.
#[cfg_attr(
    windows,
    ignore = "windows oracle: the second implementation prefixes a `\\` to its digest, as `sha256sum` does for a name that holds a `\\`"
)]
#[test]
fn a_second_implementation_agrees_on_subjects_of_many_blocks() {
    let subjects: Vec<(String, Vec<u8>)> = [4095usize, 4096, 4097, 65_536, 262_145]
        .into_iter()
        .map(|length| {
            (
                format!("{length} bytes"),
                (0..length).map(|index| (index % 253) as u8).collect(),
            )
        })
        .collect();
    agree(&subjects);
}

/// Hold every subject against `sha256sum`, or skip on the terms the module
/// doc states.
fn agree(subjects: &[(String, Vec<u8>)]) {
    let required = std::env::var_os("HEADWATER_SHA256_ORACLE").is_some();
    for (name, bytes) in subjects {
        let theirs = match oracle(bytes) {
            Ok(digest) => digest,
            Err(reason) => {
                assert!(
                    !required,
                    "HEADWATER_SHA256_ORACLE is set and sha256sum did not run, so nothing \
                     holds this implementation against a second one: {reason}"
                );
                eprintln!(
                    "note: sha256sum did not run, so this implementation is held only against \
                     the published vectors. Install coreutils, or set HEADWATER_SHA256_ORACLE \
                     to make its absence a failure.\n{reason}"
                );
                return;
            }
        };
        assert_eq!(
            headwater_hash::hex(bytes),
            theirs,
            "the two implementations disagree on {name}"
        );
        assert_eq!(
            headwater_hash::digest(bytes),
            format!("sha256:{theirs}"),
            "the named form is not the hexadecimal one for {name}"
        );
        // The incremental path, fed in uneven pieces that cross block
        // boundaries at every offset, against the same second implementation.
        let mut hasher = headwater_hash::Hasher::new();
        let mut rest = bytes.as_slice();
        let mut piece = 1;
        while !rest.is_empty() {
            let take = piece.min(rest.len());
            hasher.update(&rest[..take]);
            rest = &rest[take..];
            piece = piece % 97 + 13;
        }
        assert_eq!(
            hasher.finish_hex(),
            theirs,
            "the incremental path disagrees with sha256sum on {name}"
        );
    }
}
