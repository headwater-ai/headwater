// SPDX-License-Identifier: Apache-2.0
//! A package that is one file: a manifest that holds the taxonomy, and that
//! ends in the release record of the package.
//!
//! [HW-DR-0194](../../../../docs/decisions/0194-a-one-file-package-holds-its-release-record-as-the-last-block-of-the-manifest-and-the-digest-covers-the-text-above-it.md)
//! rules on the form, and [`declared`] and [`Manifest::open`] are the test for
//! it. A directory with a `release.yml` is never in this form, whatever its
//! manifest says, so [`release`](crate::release) reads it by the rule for that
//! file.
//!
//! # What holds each byte
//!
//! The file states a digest of itself, so the digest is over a part of it: the
//! text above the line `release:`, which [`Manifest::above`] gives. That leaves
//! the block, and no digest covers it. [`Manifest::record`] holds it instead.
//! It reads the values, renders them with [`render`], and refuses a block that
//! is not that text. So the block has one spelling for one record, and the
//! release digest in it is the digest of its own member list. A caller that
//! holds a pin compares it with that digest, and then no byte of the file is
//! free.
//!
//! The place of the block comes from the span of the parser's key and never
//! from a search of the text for `release:`.

use crate::package::{contents_of, MANIFEST, REQUIRES_ENGINE};
use crate::release::{self, Member, Release, ReleaseError, Version, RECORD};
use headwater_yaml::Mapping;
use std::path::{Component, Path};

/// The top-level key of the manifest that holds the record.
pub const BLOCK: &str = "release";

/// The top-level key of the manifest that holds the taxonomy.
pub const TAXONOMY: &str = "taxonomy";

/// The format of the block. It is not [`release::FORMAT`], because the header
/// of that file states an identity and this block leaves it to the manifest.
pub const FORMAT: u32 = 2;

/// The first engine that reads the form, which is the floor that a package in
/// it states.
pub const FIRST_ENGINE: &str = "0.19.0";

/// Whether a declared path is the package's own manifest, with each `.` left
/// out.
///
/// The test reads the path as written and not the file it reaches, so a link
/// with another name is another file.
pub fn names_the_manifest(declared: &str) -> bool {
    Path::new(declared)
        .components()
        .filter(|part| !matches!(part, Component::CurDir))
        .eq(Path::new(MANIFEST).components())
}

/// Whether a manifest says that it holds the taxonomy itself.
///
/// This is the half of the form that a manifest states. The other half is that
/// no [`RECORD`] is beside it, which [`has_a_record_file`] answers.
pub fn declared(manifest: &Mapping) -> bool {
    release::text_of(&contents_of(manifest), TAXONOMY).is_some_and(names_the_manifest)
}

/// Whether a manifest has any mark of a package in this form, or of one that
/// was in it before somebody edited the manifest.
///
/// A reader that has verified nothing asks this and not [`declared`], because
/// one byte on the `contents.taxonomy` line makes `declared` false. The marks
/// are that line, either block of the form, and a line that names no file. A
/// package that lost its `release.yml` still names its taxonomy file, so it has
/// none of them.
pub fn marked(dir: &Path, manifest: &Mapping) -> bool {
    let contents = contents_of(manifest);
    let named = release::text_of(&contents, TAXONOMY);
    declared(manifest)
        || manifest.get(TAXONOMY).is_some()
        || manifest.get(BLOCK).is_some()
        || !named.is_some_and(|named| dir.join(named).is_file())
}

/// Whether anything has the name of the record file in `dir`. A link that
/// leads nowhere counts, so that a walk which leaves that name out leaves out
/// nothing that the form does not see.
pub fn has_a_record_file(dir: &Path) -> bool {
    std::fs::symlink_metadata(dir.join(RECORD)).is_ok()
}

/// The manifest of a package in this form.
pub struct Manifest {
    text: String,
    map: Mapping,
    /// Where the key of the block starts, and `None` where there is no block:
    /// the source that a person maintains.
    block: Option<usize>,
}

impl Manifest {
    /// The manifest of `dir`, or `None` where the directory is not in this
    /// form.
    ///
    /// A file that is no YAML cannot say which form it has. Where a line of it
    /// is `release:`, it is an error and not `None`, so that a damaged package
    /// is not reported as one that nobody published.
    pub fn open(dir: &Path) -> Result<Option<Manifest>, ReleaseError> {
        let path = dir.join(MANIFEST);
        if has_a_record_file(dir) || !path.is_file() {
            return Ok(None);
        }
        match std::fs::read_to_string(&path) {
            Ok(text) => Manifest::from_text(text),
            Err(_) => Ok(None),
        }
    }

    fn from_text(text: String) -> Result<Option<Manifest>, ReleaseError> {
        let loaded = match headwater_yaml::load(&text) {
            Ok(loaded) => loaded,
            Err(errors) if text.lines().any(|line| line == "release:") => {
                return Err(ReleaseError::Unreadable(format!(
                    "{MANIFEST} holds it, and that file does not load: {}",
                    headwater_yaml::error::render(&errors)
                )))
            }
            Err(_) => return Ok(None),
        };
        let Some(map) = loaded.value.as_map().filter(|map| declared(map)) else {
            return Ok(None);
        };
        Ok(Some(Manifest {
            block: map.key_span(BLOCK).map(|span| span.start.offset),
            map: map.clone(),
            text,
        }))
    }

    /// The whole text of the file.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The text that the member digest of the manifest is over: everything
    /// above the block, and the whole file where there is no block.
    pub fn above(&self) -> &str {
        &self.text[..self.block.unwrap_or(self.text.len())]
    }

    /// The release record that the block states, with the identity that the
    /// manifest states above it.
    ///
    /// It does not compare [`above`](Manifest::above) with the member digest.
    /// [`release::diverged`] does that, so an edit above the block leaves the
    /// record readable, and `taxonomy vendor` can install the pinned bytes
    /// over it.
    pub fn record(&self, dir: &Path) -> Result<Release, ReleaseError> {
        let (Some(at), Some(last)) = (self.block, self.map.entries().last()) else {
            return Err(ReleaseError::Absent(dir.to_path_buf()));
        };
        let malformed = |what: &str| Err(ReleaseError::Malformed(format!("in {MANIFEST}, {what}")));
        if last.key.value != BLOCK {
            return malformed(&format!(
                "`{}` follows the `{BLOCK}` block, and that block is the last one of the file",
                last.key.value
            ));
        }
        let Some(header) = last.value.value.as_map() else {
            return malformed(&format!("`{BLOCK}` is not a mapping"));
        };
        let format = match release::format_of(header) {
            Ok(format) => format,
            Err(why) => return malformed(why),
        };
        if format != FORMAT.to_string() {
            return malformed(&format!(
                "the `{BLOCK}` block declares format `{format}` and this engine reads {FORMAT}. \
                 Take an engine that reads format `{format}`"
            ));
        }
        let (digest, members) = release::stated(header)?;
        let starts_a_line = self.above().ends_with('\n');
        let block = headwater_hash::lf(&self.text.as_bytes()[at..]);
        if !starts_a_line || *block != *render(&digest, &members).as_bytes() {
            return malformed(&format!(
                "the `{BLOCK}` block is not the text that a publish writes for its values, so \
                 somebody edited it"
            ));
        }
        Ok(identified(&self.map, digest, members))
    }
}

/// A release with the identity that a manifest states.
fn identified(manifest: &Mapping, digest: String, members: Vec<Member>) -> Release {
    let text = |key| release::text_of(manifest, key).map(str::to_string);
    Release {
        package: text("package").unwrap_or_default(),
        version: text("version").unwrap_or_default(),
        requires_engine: text(REQUIRES_ENGINE),
        digest,
        members,
    }
}

/// The one text of a block. The members are sorted here, so a block with two
/// member entries exchanged is another text although it has the same digest.
fn render(digest: &str, members: &[Member]) -> String {
    let mut sorted = members.to_vec();
    sorted.sort();
    let mut out = format!("{BLOCK}:\n  format: {FORMAT}\n  digest: {digest}\n  members:\n");
    for Member { path, digest } in &sorted {
        // A path such as `a #b.md` is another value with no quotation marks.
        let plain = |found: char| found.is_ascii_alphanumeric() || "._-/".contains(found);
        let path = match path.chars().all(plain) {
            true => path.clone(),
            false => crate::render::quoted(path),
        };
        out.push_str(&format!("    - path: {path}\n      digest: {digest}\n"));
    }
    out
}

/// The text of a source manifest with its release record under it, and that
/// record. `rest` is every other file of the package.
///
/// The text of the source is kept as it is, with a line ending added where the
/// last line has none. The result is read back here, before anything is
/// written, so a source whose form takes no block under it is a refusal: a
/// flow mapping at the root, or a `...` that ends the document.
pub fn sealed(source: &str, rest: &[Member]) -> Result<(String, Release), String> {
    let mut text = source.to_string();
    if !text.ends_with('\n') {
        text.push('\n');
    }
    let mut members = rest.to_vec();
    members.push(Member {
        path: MANIFEST.to_string(),
        digest: headwater_hash::content_digest(text.as_bytes()),
    });
    members.sort();
    let digest = release::digest_of(&members);
    text.push_str(&render(&digest, &members));

    let refused = |why: String| {
        format!(
            "a publish adds the release record to the end of this manifest as a top-level \
             `{BLOCK}:` block, and the result does not read back: {why}. Write the manifest as a \
             block mapping with no `...` line at its end and no `{BLOCK}` key of its own"
        )
    };
    let read = Manifest::from_text(text).map_err(|error| refused(error.to_string()))?;
    let Some(read) = read else {
        return Err(refused("it is no longer one manifest".to_string()));
    };
    let release = read
        .record(Path::new(MANIFEST))
        .map_err(|error| refused(error.to_string()))?;
    if release.members != members {
        return Err(refused("it states another record".to_string()));
    }
    Ok((read.text, release))
}

/// Hold a source in this form to what a publish of it needs: an engine floor,
/// and a manifest that takes the record under it.
pub fn publishable(directory: &Path, manifest: &Mapping) -> Result<(), String> {
    floor(release::text_of(manifest, REQUIRES_ENGINE), release::ENGINE)?;
    let text = std::fs::read_to_string(directory.join(MANIFEST))
        .map_err(|error| format!("the manifest cannot be read: {error}"))?;
    sealed(&text, &[]).map(|_| ())
}

/// The lowest version that a package in this form may ask for.
///
/// It is [`FIRST_ENGINE`], or the version of `engine` where that is lower. An
/// engine that runs this code reads the form whatever it calls itself, and a
/// build from the main branch has the version of the last release until the
/// next one.
fn first(engine: &str) -> Result<&str, String> {
    let earlier = Version::read(engine)?
        .precedence(&Version::read(FIRST_ENGINE)?)
        .is_lt();
    Ok(if earlier { engine } else { FIRST_ENGINE })
}

/// The range that a generated manifest in this form states, from the range of
/// the package it is generated from.
///
/// A plain publish refuses a low range, because its publisher can write another
/// one. The publisher of an assembly cannot edit the manifest of upstream, so
/// the engine adds the floor to the range. A range holds only where each of its
/// comparators holds, so the result admits what both of them admit.
///
/// A range that leaves no engine is an error here. A publish does not reach it,
/// because it refuses a source whose range does not admit the engine that runs,
/// and that engine is not below the floor.
pub fn raised(range: Option<&str>) -> Result<String, String> {
    raise(range, release::ENGINE)
}

fn raise(range: Option<&str>, engine: &str) -> Result<String, String> {
    let first = first(engine)?;
    let Some(range) = range else {
        return Ok(format!(">={first}"));
    };
    let admits = |bound: String| {
        release::overlap(range, &bound)
            .map_err(|why| format!("its `requires_engine: \"{range}\"` cannot be read: {why}"))
    };
    if !admits(format!(">={first}"))? {
        return Err(format!(
            "it states `requires_engine: \"{range}\"`, which admits no engine from {first}, and \
             {first} is the first engine that reads such a package"
        ));
    }
    match admits(format!("<{first}"))? {
        true => Ok(format!("{range} >={first}")),
        false => Ok(range.to_string()),
    }
}

/// Refuse a range that admits an engine which cannot read the form.
///
/// [`first`] is the floor.
fn floor(range: Option<&str>, engine: &str) -> Result<(), String> {
    let first = first(engine)?;
    let says = match range {
        None => "states no `requires_engine`".to_string(),
        Some(range) => {
            let admits = release::overlap(range, &format!("<{first}"))
                .map_err(|why| format!("`requires_engine: \"{range}\"` cannot be read: {why}"))?;
            if !admits {
                return Ok(());
            }
            format!("states `requires_engine: \"{range}\"`, which admits an earlier one")
        }
    };
    Err(format!(
        "`contents.{TAXONOMY}` names {MANIFEST}, and the first engine that reads such a package \
         is {first}. This manifest {says}. Write `requires_engine: \">={first}\"`"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The floor is the first engine that reads the form, and an engine that
    /// runs this code under an earlier number is one that reads it.
    #[test]
    fn a_range_that_admits_an_engine_before_the_form_is_refused() {
        for (engine, range, writes) in [
            ("0.18.0", None, Some("0.18.0")),
            ("0.18.0", Some(">=0.17.0"), Some("0.18.0")),
            ("0.18.0", Some(">=0.18.0"), None),
            ("0.19.0", Some(">=0.18.0"), Some("0.19.0")),
            ("0.19.0", Some(">=0.19.0 <2"), None),
            ("0.20.0", None, Some("0.19.0")),
            ("0.20.0", Some("<2"), Some("0.19.0")),
            ("0.20.0", Some(">=0.19.0"), None),
            ("0.20.0", Some(">=0.20.0"), None),
        ] {
            let read = floor(range, engine);
            match writes {
                None => assert_eq!(read, Ok(()), "{engine} {range:?}"),
                Some(first) => {
                    let why = read.expect_err("the range is refused");
                    let remedy = format!("Write `requires_engine: \">={first}\"`");
                    assert!(why.ends_with(&remedy), "{engine} {range:?}: {why}");
                }
            }
        }
        let why = floor(Some("soon"), "0.19.0").expect_err("no range");
        assert!(why.contains("cannot be read"), "{why}");
    }

    /// The range of a generated manifest: what upstream admits, less each engine
    /// that cannot read the form. [`floor`] takes each result, so an assembly
    /// ships no range that a plain publish refuses.
    #[test]
    fn a_range_is_raised_to_the_first_engine_that_reads_the_form() {
        for (range, at_18, at_19) in [
            (None, Some(">=0.18.0"), Some(">=0.19.0")),
            (
                Some(">=0.16.0 <2"),
                Some(">=0.16.0 <2 >=0.18.0"),
                Some(">=0.16.0 <2 >=0.19.0"),
            ),
            (
                Some(">=0.19.0 <2"),
                Some(">=0.19.0 <2"),
                Some(">=0.19.0 <2"),
            ),
            (Some("<2"), Some("<2 >=0.18.0"), Some("<2 >=0.19.0")),
            (Some(">=0.18.0 <0.19"), Some(">=0.18.0 <0.19"), None),
            (Some("<0.18"), None, None),
        ] {
            for (engine, expected) in [("0.18.0", at_18), ("0.19.0", at_19), ("0.20.0", at_19)] {
                let read = raise(range, engine);
                match expected {
                    Some(expected) => {
                        assert_eq!(read.as_deref(), Ok(expected), "{engine} {range:?}");
                        assert_eq!(floor(Some(expected), engine), Ok(()), "{engine} {range:?}");
                    }
                    None => {
                        let why = read.expect_err("no engine is left");
                        let named = range.expect("a range");
                        assert!(why.contains(named), "{engine} {range:?}: {why}");
                    }
                }
            }
        }
        let why = raise(Some("soon"), "0.19.0").expect_err("no range");
        assert!(why.contains("cannot be read"), "{why}");
    }

    #[test]
    fn the_manifest_is_named_by_its_path_with_each_dot_left_out() {
        for path in ["package.yml", "./package.yml", "././package.yml"] {
            assert!(names_the_manifest(path), "{path}");
        }
        for path in ["taxonomy.yml", "sub/package.yml", "../package.yml", ""] {
            assert!(!names_the_manifest(path), "{path}");
        }
    }

    /// Each mark of the form is one with none of the others beside it, and a
    /// package that only lost its record file has none.
    #[test]
    fn each_mark_of_the_form_is_enough_alone() {
        // The directory of this crate, which holds a `Cargo.toml`.
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let there = "contents: {taxonomy: Cargo.toml}\n";
        for (text, expected) in [
            (there.to_string(), false),
            ("contents: {taxonomy: package.yml}\n".to_string(), true),
            (format!("{there}taxonomy: {{}}\n"), true),
            (format!("{there}release: {{}}\n"), true),
            ("contents: {taxonomy: Cargo.tomm}\n".to_string(), true),
            ("contents: {taxonomy: src}\n".to_string(), true),
            ("contents: {}\n".to_string(), true),
        ] {
            let loaded = headwater_yaml::load(&text).expect("it loads");
            let manifest = loaded.value.as_map().expect("a mapping");
            assert_eq!(marked(dir, manifest), expected, "{text}");
        }
    }

    /// A person can check the member digest with a text tool that stops at the
    /// first line `release:`, so no such line is inside a value above it.
    #[test]
    fn no_line_above_the_block_reads_as_its_key() {
        let head = "package: a/b\ncontents:\n  taxonomy: package.yml\n";
        for value in [
            "\"one\nrelease:\n  two\"",
            "'one\nrelease:\n  two'",
            "one\nrelease:\n  two",
        ] {
            let text = format!("{head}note: {value}\n");
            let sealed = sealed(&text, &[]);
            assert!(sealed.is_err(), "{value}: {sealed:?}");
        }
    }
}
