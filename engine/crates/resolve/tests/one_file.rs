// SPDX-License-Identifier: Apache-2.0
//! A package that is one `package.yml`, which ends in its own release record
//! (HW-DR-0194).
//!
//! `publish.rs` holds the two verbs over a package with a `release.yml`. These
//! hold what differs where the record is a block of the manifest: which bytes
//! the digest is over, what holds the other bytes, and which sources a publish
//! refuses because their manifest cannot take the block.

use headwater_resolve::one_file::{Manifest, FIRST_ENGINE};
use headwater_resolve::package;
use headwater_resolve::release::{self, Divergence, ReleaseError};
use std::path::{Path, PathBuf};

/// A tree that removes itself, named for the case that made it.
struct Scratch(PathBuf);

impl Scratch {
    fn new(case: &str) -> Self {
        let at =
            std::env::temp_dir().join(format!("headwater-one-file-{}-{case}", std::process::id()));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the scratch tree is made");
        Scratch(at)
    }

    fn write(&self, relative: &str, text: &str) -> PathBuf {
        let path = self.0.join(relative);
        std::fs::create_dir_all(path.parent().expect("it has a parent"))
            .expect("the parent is made");
        std::fs::write(&path, text).expect("the file is written");
        path
    }

    /// Publish `source` as the manifest of a package, with nothing beside it.
    fn publish(&self, source: &str) -> Result<(PathBuf, release::Release), String> {
        self.write("source/package.yml", source);
        let out = self.0.join("artifact");
        package::publish_from(&self.0, &self.0.join("source"), &out)
            .map(|record| (out, record))
            .map_err(|errors| headwater_resolve::render_errors(&errors))
    }

    /// The refusal of a publish of `source`, which has to write nothing.
    fn refusal(&self, source: &str) -> String {
        let refused = self.publish(source).expect_err("the publish is refused");
        assert!(!self.0.join("artifact").exists(), "{refused}");
        refused
    }

    /// The installed manifest of a consumer that vendored `artifact`.
    fn vendor(&self, artifact: &Path, digest: &str) -> Result<PathBuf, String> {
        let consumer = self.0.join("consumer");
        std::fs::create_dir_all(&consumer).expect("the consumer is made");
        package::vendor(&consumer, artifact, digest)
            .map(|_| consumer.join(".headwater/packages/acme-fixture/package.yml"))
            .map_err(|errors| headwater_resolve::render_errors(&errors))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A source whose manifest holds the taxonomy. The prose has a character of
/// more than one byte, so an offset in characters cuts the text elsewhere.
fn source() -> String {
    format!(
        "\
# Größe — the acme package.
package: acme/fixture
version: 1.0.0
requires_engine: \">={}\"
contents:
  taxonomy: ./package.yml
taxonomy:
  taxonomy: acme/fixture
  version: 1.0.0
  purposes:
    rationale: {{intent: explain why a choice was made and what it forecloses}}
  kinds:
    note: {{purpose: rationale}}
  shelves:
    notes: {{path: docs/notes/**, homogeneous: true, kind: note}}
",
        release::ENGINE
    )
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).expect("the file reads")
}

fn directory(manifest: &Path) -> &Path {
    manifest.parent().expect("a manifest is in a directory")
}

/// The digest a person computes with a text tool: the text above the line
/// `release:`, and then the one line of the member list.
fn by_hand(manifest: &str) -> String {
    let above = &manifest[..manifest.find("\nrelease:\n").expect("the block") + 1];
    let member = headwater_hash::digest(above.as_bytes());
    headwater_hash::digest(format!("package.yml\t{member}\n").as_bytes())
}

#[test]
fn the_digest_is_over_the_text_above_the_block() {
    let source = source();
    for (case, given, carried) in [
        ("as-is", source.clone(), source.clone()),
        (
            "byte-order-mark",
            format!("\u{feff}{source}"),
            format!("\u{feff}{source}"),
        ),
        (
            "no-last-newline",
            source.trim_end().to_string(),
            source.clone(),
        ),
        (
            "comment-last",
            format!("{source}# the end"),
            format!("{source}# the end\n"),
        ),
    ] {
        let scratch = Scratch::new(case);
        let (out, record) = scratch.publish(&given).expect("it publishes");
        let text = read(&out.join("package.yml"));
        assert!(text.starts_with(&carried), "{case}: {text}");
        assert!(
            text[carried.len()..].starts_with("release:\n"),
            "{case}: {text}"
        );
        assert_eq!(record.digest, by_hand(&text), "{case}");
        assert_eq!(release::at(&out).expect("it reads"), record, "{case}");
        assert_eq!(
            (record.package.as_str(), record.version.as_str()),
            ("acme/fixture", "1.0.0")
        );
        release::verify(&out, &record.digest).expect("it verifies");
    }
}

/// An edit above the block leaves the record readable, so the pinned artifact
/// installs over it. An edit in the block does not, and the refusal names the
/// installed directory.
#[test]
fn vendoring_again_repairs_a_manifest_that_a_person_edited_above_the_record() {
    let scratch = Scratch::new("repair");
    let (out, record) = scratch.publish(&source()).expect("it publishes");
    let installed = scratch.vendor(&out, &record.digest).expect("it installs");
    let text = read(&installed);

    std::fs::write(&installed, text.replace("explain why", "explain how")).expect("edited");
    let resident = release::at(directory(&installed)).expect("the record still reads");
    let moved = release::diverged(directory(&installed), &resident).expect("the bytes read");
    assert!(
        matches!(&moved[..], [Divergence::Changed { path, .. }] if path == "package.yml"),
        "{moved:?}"
    );
    let drift = release::pinned(Some(directory(&installed)), &record.digest)
        .drift
        .expect("an edited manifest is drift");
    assert!(
        drift.to_string().contains("the vendored bytes hash to"),
        "{drift}"
    );
    assert!(
        drift.to_string().contains("package.yml was published as"),
        "{drift}"
    );
    scratch
        .vendor(&out, &record.digest)
        .expect("the pinned bytes install again");
    assert_eq!(read(&installed), text);

    std::fs::write(&installed, format!("{text}# a note\n")).expect("edited");
    let refused = scratch
        .vendor(&out, &record.digest)
        .expect_err("the record does not read");
    assert!(
        refused.contains(".headwater/packages/acme-fixture"),
        "{refused}"
    );
    assert!(refused.contains("somebody edited it"), "{refused}");
}

/// A block that is not the one text for its values is refused, and a pin over
/// the text above it does not let it through.
#[test]
fn a_record_that_is_not_the_text_a_publish_writes_is_refused() {
    let scratch = Scratch::new("spellings");
    let (out, record) = scratch.publish(&source()).expect("it publishes");
    let manifest = out.join("package.yml");
    let text = read(&manifest);
    let (above, block) = text.split_at(text.find("release:\n").expect("the block"));
    let indented: String = source().lines().map(|line| format!(" {line}\n")).collect();
    let other = headwater_hash::digest(b"another member list");
    let member = format!("package.yml\t{other}\n");
    let consistent = format!(
        "{above}release:\n  format: 2\n  digest: {}\n  members:\n    - path: package.yml\n      digest: {other}\n",
        headwater_hash::digest(member.as_bytes())
    );
    for (what, edited, says) in [
        (
            "a comment under it",
            format!("{text}# a note\n"),
            "somebody edited it",
        ),
        (
            "a quoted value",
            text.replace("format: 2", "format: \"2\""),
            "somebody edited it",
        ),
        (
            "a second key in it",
            text.replace("  members:", "  by: me\n  members:"),
            "somebody edited it",
        ),
        (
            "a last line with no ending",
            text.trim_end().to_string(),
            "somebody edited it",
        ),
        (
            "a key after it",
            format!("{text}interview: none\n"),
            "`interview` follows",
        ),
        (
            "a later format",
            text.replace("format: 2", "format: 3"),
            "format `3`",
        ),
        (
            "no format",
            text.replace("  format: 2\n", ""),
            "in package.yml, the `release` block declares no `format`",
        ),
        (
            "an empty format",
            text.replace("format: 2", "format: \"\""),
            "in package.yml, the `release` block declares `format` with no value",
        ),
        (
            "a scalar",
            format!("{above}release: none\n"),
            "is not a mapping",
        ),
        (
            "no digest",
            format!("{above}release:\n  format: 2\n"),
            "declares no digest",
        ),
        // Every key of the file at column 1, and the block with it.
        (
            "a key that is not at column 0",
            format!("{indented} {block}"),
            "somebody edited it",
        ),
        ("another member list", consistent, "this repository pins"),
        (
            "no block at all",
            above.to_string(),
            "carries no release.yml",
        ),
    ] {
        std::fs::write(&manifest, &edited).expect("the edit is written");
        let refused = release::verify(&out, &record.digest)
            .expect_err(what)
            .to_string();
        assert!(refused.contains(says), "{what}: {refused}");
        assert!(!refused.contains("``"), "{what}: {refused}");
        let read = release::pinned(Some(&out), &record.digest);
        let drift = read
            .drift
            .unwrap_or_else(|| panic!("the pin holds over {what}"));
        // The indented text is other bytes above the block as well.
        if edited.starts_with(above) {
            assert!(drift.to_string().contains(says), "{what}: {drift}");
        }
    }
}

/// Two member entries exchanged give one digest, so the text alone tells them
/// apart. The path with a `#` has to be quoted to read back.
#[test]
fn the_members_of_a_record_have_one_order_and_a_path_reads_back() {
    let scratch = Scratch::new("members");
    scratch.write("source/notes/a #b.md", "# A note\n");
    scratch.write(
        "source/notes/release.yml",
        "a: file with the name of a record\n",
    );
    let (out, record) = scratch.publish(&source()).expect("it publishes");
    let paths: Vec<&str> = record.members.iter().map(|m| m.path.as_str()).collect();
    assert_eq!(paths, ["notes/a #b.md", "notes/release.yml", "package.yml"]);
    release::verify(&out, &record.digest).expect("it verifies");

    let manifest = out.join("package.yml");
    let text = read(&manifest);
    let entry = |path: &str, digest: &str| format!("    - path: {path}\n      digest: {digest}\n");
    let first = entry("\"notes/a #b.md\"", &record.members[0].digest);
    let second = entry("notes/release.yml", &record.members[1].digest);
    let exchanged = text.replace(&format!("{first}{second}"), &format!("{second}{first}"));
    assert_ne!(exchanged, text, "the two entries were found");
    std::fs::write(&manifest, exchanged).expect("the edit is written");
    let refused = release::verify(&out, &record.digest).expect_err("another order is an edit");
    assert!(
        refused.to_string().contains("somebody edited it"),
        "{refused}"
    );
}

/// A checkout with CRLF line endings meets the same pin, and a read set takes
/// the digest of the file as it stands.
#[test]
fn a_crlf_checkout_of_a_one_file_package_meets_its_pin() {
    let scratch = Scratch::new("crlf");
    let (out, record) = scratch.publish(&source()).expect("it publishes");
    let manifest = out.join("package.yml");
    let crlf = read(&manifest).replace('\n', "\r\n");
    std::fs::write(&manifest, &crlf).expect("the CRLF checkout");
    let installed = scratch.vendor(&out, &record.digest).expect("it installs");
    assert_eq!(read(&installed), crlf);
    let reading = release::pinned(Some(directory(&installed)), &record.digest);
    assert_eq!(reading.drift, None);
    assert!(!reading.legacy);
    assert_eq!(
        reading.manifest,
        Some(headwater_hash::digest(crlf.as_bytes()))
    );

    // A pin over the raw bytes of the whole file is one that no engine wrote.
    let member = release::Member {
        path: "package.yml".to_string(),
        digest: headwater_hash::digest(crlf.as_bytes()),
    };
    let raw = release::pinned(Some(directory(&installed)), &release::digest_of(&[member]));
    assert!(!raw.legacy && raw.drift.is_some());
}

/// The pin over raw bytes still holds a package with a `release.yml`, and only
/// the pin that is over them (#2224).
#[test]
fn a_pin_over_raw_bytes_holds_a_crlf_package_with_a_record_file() {
    let scratch = Scratch::new("legacy");
    let file = scratch.write("package/package.yml", "package: a/b\r\nversion: 1.0.0\r\n");
    let digest = headwater_hash::digest(read(&file).as_bytes());
    let path = "package.yml".to_string();
    let raw = release::digest_of(&[release::Member { path, digest }]);
    let reading = release::pinned(Some(directory(&file)), &raw);
    assert!(reading.legacy && reading.drift.is_none());
    let reading = release::pinned(Some(directory(&file)), "sha256:another");
    assert!(!reading.legacy && reading.drift.is_some());
}

/// A manifest that cannot take a block under it is refused before a byte is
/// written, and so is one that already has the block.
#[test]
fn a_source_whose_manifest_cannot_take_the_record_is_refused() {
    let source = source();
    let taxonomy = "taxonomy: {taxonomy: acme/fixture, version: 1.0.0, purposes: {rationale: {intent: explain why}}, kinds: {note: {purpose: rationale}}, shelves: {notes: {path: docs/notes/**, homogeneous: true, kind: note}}}";
    let flow = format!(
        "{{package: acme/fixture, version: 1.0.0, requires_engine: \">={}\", contents: {{taxonomy: package.yml}}, {taxonomy}}}\n",
        release::ENGINE
    );
    let indented: String = source.lines().map(|line| format!(" {line}\n")).collect();
    for (case, given) in [
        ("flow", flow),
        ("end-marker", format!("{source}...\n")),
        ("indented", indented),
        ("own-key", format!("{source}release: none\n")),
    ] {
        let refused = Scratch::new(case).refusal(&given);
        assert!(refused.contains("does not read back"), "{case}: {refused}");
        assert!(refused.contains("source/package.yml"), "{case}: {refused}");
    }
}

/// A vendored one-file package is no source, and an edit of its record does
/// not make it one.
#[test]
fn a_publish_of_a_vendored_one_file_package_is_refused() {
    let scratch = Scratch::new("republish");
    let (out, record) = scratch.publish(&source()).expect("it publishes");
    let installed = scratch.vendor(&out, &record.digest).expect("it installs");
    let again = |says: &str| {
        let to = scratch.0.join("again");
        let refused = package::publish_from(&scratch.0, directory(&installed), &to)
            .map(|record| record.digest)
            .map_err(|errors| headwater_resolve::render_errors(&errors))
            .expect_err("a vendored package is no source");
        assert!(refused.contains(says), "{refused}");
        assert!(!to.exists(), "{refused}");
    };
    again("carries a release record");
    let text = read(&installed);
    std::fs::write(&installed, format!("{text}# a note\n")).expect("edited");
    again("does not read back");
}

/// What a manifest that names itself still has to hold.
#[test]
fn a_manifest_that_names_itself_is_refused_with_no_block_and_with_a_record_file() {
    let source = source();
    let refused = Scratch::new("no-block").refusal(&source.replace("\ntaxonomy:\n", "\nother:\n"));
    assert!(
        refused.contains("holds no top-level `taxonomy:` block"),
        "{refused}"
    );

    let scratch = Scratch::new("record-file");
    scratch.write("source/release.yml", "not: a record\n");
    let refused = scratch.refusal(&source);
    assert!(refused.contains("also holds a release.yml"), "{refused}");

    let renamed = source.replace("  taxonomy: acme/fixture\n", "  taxonomy: acme/other\n");
    let refused = Scratch::new("two-names").refusal(&renamed);
    assert!(
        refused.contains(
            "the `taxonomy:` block of source/package.yml, declares `taxonomy: acme/other`"
        ),
        "{refused}"
    );

    // The source asks for the engine that runs. The refusal names the first
    // engine that reads the form, which stays where it is when a release moves
    // the engine.
    let stated = format!("requires_engine: \">={}\"\n", release::ENGINE);
    let without = source.replace(&stated, "");
    assert_ne!(without, source, "the source states its floor");
    let refused = Scratch::new("no-floor").refusal(&without);
    assert!(
        refused.contains(&format!("Write `requires_engine: \">={FIRST_ENGINE}\"`")),
        "{refused}"
    );
}

/// A name in the place of the record file takes a directory out of the form,
/// a link that leads nowhere included, because the walk leaves that name out.
#[cfg(unix)]
#[test]
fn a_dangling_link_named_as_the_record_file_is_refused() {
    let scratch = Scratch::new("dangling");
    let (out, record) = scratch.publish(&source()).expect("it publishes");
    std::os::unix::fs::symlink("nowhere", out.join("release.yml")).expect("the link is made");
    let refused = release::verify(&out, &record.digest).expect_err("a second record is refused");
    assert!(matches!(refused, ReleaseError::Absent(_)), "{refused}");
    let pinned = release::pinned(Some(&out), &record.digest);
    assert!(pinned.drift.is_some() && pinned.manifest.is_none());
}

/// A damaged file that holds a record is not reported as a package that nobody
/// published, and a manifest in the other form is.
#[test]
fn a_manifest_that_does_not_load_is_an_error_only_where_it_holds_a_record() {
    let scratch = Scratch::new("damaged");
    let (out, _) = scratch.publish(&source()).expect("it publishes");
    let manifest = out.join("package.yml");
    let text = read(&manifest).replace("kinds:\n", "kinds: [\n");
    std::fs::write(&manifest, &text).expect("the damage is written");
    let refused = release::at(&out).expect_err("the file does not load");
    assert!(matches!(refused, ReleaseError::Unreadable(_)), "{refused}");
    assert!(refused.to_string().contains("does not load"), "{refused}");

    let source = scratch.write("plain/package.yml", "package: [\n");
    assert!(matches!(
        release::at(directory(&source)),
        Err(ReleaseError::Absent(_))
    ));
    let other = "package: a/b\ncontents:\n  taxonomy: sub/package.yml\nrelease: mine\n";
    let other = scratch.write("other/package.yml", other);
    assert!(matches!(Manifest::open(directory(&other)), Ok(None)));
    assert!(matches!(
        release::at(directory(&other)),
        Err(ReleaseError::Absent(_))
    ));
}
