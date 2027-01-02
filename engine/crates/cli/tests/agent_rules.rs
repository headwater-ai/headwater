// SPDX-License-Identifier: Apache-2.0
//! The `agent_rules` projection over the Beacon corpus of the `standards-spec`
//! library entry (#2089, HW-DR-0115).
//!
//! # The defect this file exists for
//!
//! A rule file is read by an agent harness that never runs Headwater, so the
//! two things it must get right are the ones the harness reads by itself: the
//! `applyTo` glob, which decides which edits load the file, and the body, which
//! must point at the governing document and never copy it. The first case
//! asserts that the glob admits a file under the governed path with the
//! engine's own pattern matcher, not with a string compare, and that no heading
//! of the standard reaches the body.
//!
//! The second half of the first case is why the file is held by
//! `generate --check`: an edit of the standard's summary moves the pointer, and
//! the committed copy goes stale.
//!
//! Every case runs the built binary over the real maintained source, published
//! the way `taxonomy publish --from` publishes it, and over the Beacon corpus
//! assembled the way the entry's `fixtures/README.md` says.

use headwater_meta::pattern::Pattern;
use std::path::{Path, PathBuf};
use std::process::Command;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

fn entry() -> PathBuf {
    repository().join("docs/taxonomies/standards-spec/fixtures")
}

#[derive(Debug)]
struct Ran {
    code: Option<i32>,
    out: String,
    err: String,
}

/// A scratch tree that removes itself. The label keeps two cases apart, because
/// cargo runs them as threads of one process and the pid alone names one
/// directory for both.
struct Root(PathBuf);

impl Root {
    fn scratch(label: &str) -> Root {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-agent-rules-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the scratch tree is made");
        Root(at)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn run(root: &Path, arguments: &[&str]) -> Ran {
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(arguments)
        .arg("--root")
        .arg(root)
        .output()
        .expect("the binary runs");
    Ran {
        code: output.status.code(),
        out: String::from_utf8_lossy(&output.stdout).into_owned(),
        err: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().expect("the path has a parent"))
        .expect("the parent is made");
    std::fs::write(path, text).expect("the file is written");
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn copy_tree(from: &Path, to: &Path) {
    for entry in std::fs::read_dir(from).expect("the directory reads") {
        let entry = entry.expect("the entry reads");
        let target = to.join(entry.file_name());
        match entry.file_type().expect("the type reads").is_dir() {
            true => copy_tree(&entry.path(), &target),
            false => {
                std::fs::create_dir_all(to).expect("the directory is made");
                std::fs::copy(entry.path(), &target).expect("the file is copied");
            }
        }
    }
}

/// The real maintained source, published into `<root>/release`, and the
/// version and digest a consumer pins it by.
fn publish(root: &Root) -> (PathBuf, String, String) {
    let artifact = root.path().join("release");
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .arg("taxonomy")
        .arg("publish")
        .arg("--from")
        .arg(repository().join("taxonomy-source/headwater-standard"))
        .arg("--out")
        .arg(&artifact)
        .arg("--root")
        .arg(repository())
        .output()
        .expect("the binary runs");
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let release = headwater_resolve::release::read(
        &std::fs::read_to_string(artifact.join("release.yml")).expect("the release reads"),
    )
    .expect("the published record reads");
    let manifest =
        std::fs::read_to_string(artifact.join("package.yml")).expect("the manifest reads");
    let version = manifest
        .lines()
        .find_map(|line| line.strip_prefix("version: "))
        .expect("the manifest declares a version")
        .trim()
        .to_string();
    (artifact, version, release.digest)
}

/// The projection every case declares: rule files for the `standards` shelf.
const PROJECTION: &str = "    - kind: agent_rules\n      for: [standards]\n      output: \".github/instructions/{name}.instructions.md\"\n      budget: {per_file: 600, aggregate: 8192}\n";

/// The clause a pointer adds when nobody accepted the governing document.
const UNACCEPTED: &str = "No person has accepted that document.";

/// The rule file the API design standard owns.
const RULE: &str = ".github/instructions/api-design.instructions.md";

/// Gives the document at `path` a `governs` edge to `src/api/**`, written under
/// its existing `relations` block.
fn govern(path: &Path) {
    let text = read(path);
    assert!(
        text.contains("relations:\n"),
        "{} has no relations block, so no governs edge would be written",
        path.display()
    );
    let text = text.replacen(
        "relations:\n",
        "relations:\n  governs:\n    - src/api/**\n",
        1,
    );
    std::fs::write(path, text).expect("the document is rewritten");
}

/// The Beacon corpus, assembled as the entry's `fixtures/README.md` says, with
/// the agent rules projection declared and `governs: src/api/**` on the API
/// design standard. Resolved, and not yet generated.
fn beacon(root: &Root) -> PathBuf {
    beacon_declaring(root, PROJECTION)
}

/// [`beacon`] with `projection` declared in place of [`PROJECTION`].
fn beacon_declaring(root: &Root, projection: &str) -> PathBuf {
    let published = publish(root);
    let consumer = root.path().join("consumer");
    assemble(&published, &consumer, projection);
    consumer
}

/// The Beacon corpus of [`beacon_declaring`], assembled and resolved at
/// `consumer` against a release [`publish`] already made.
fn assemble(published: &(PathBuf, String, String), consumer: &Path, projection: &str) {
    let (artifact, version, digest) = published;
    copy_tree(&entry().join("corpus/docs"), &consumer.join("docs"));
    govern(&consumer.join("docs/standards/api-design.md"));
    write(&consumer.join("src/api/x.rs"), "fn main() {}\n");
    write(
        &consumer.join(".headwater/overlay.yml"),
        &format!(
            "add:\n  identifier_schemes.standard_id.namespace: SCR\n  identifier_schemes.functional_spec_id.namespace: SCR\n  identifier_schemes.technical_spec_id.namespace: SCR\n  identifier_schemes.decision_id.namespace: SCR\nadd_to:\n  projections:\n{projection}"
        ),
    );
    write(
        &consumer.join(".headwater/taxonomy.yml"),
        &format!(
            "taxonomy:\n  package: headwater/standard\n  version: {version}\n  digest: {digest}\n  bundles: [standards-spec]\n  overlay: .headwater/overlay.yml\ncorpus:\n  root: docs\n"
        ),
    );
    let vendored = run(
        consumer,
        &[
            "taxonomy",
            "vendor",
            artifact.to_str().expect("the artifact is UTF-8"),
        ],
    );
    assert_eq!(vendored.code, Some(0), "{vendored:?}");
    let resolved = run(consumer, &["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "{resolved:?}");
}

/// The front matter of a rule file, which must open on line 1.
fn front_matter(text: &str) -> &str {
    let rest = text
        .strip_prefix("---\n")
        .unwrap_or_else(|| panic!("line 1 of the rule file is `---`\n{text}"));
    let end = rest
        .find("\n---\n")
        .unwrap_or_else(|| panic!("the front matter closes\n{text}"));
    &rest[..end]
}

#[test]
fn a_standard_that_governs_src_api_writes_one_rule_file_whose_apply_to_admits_a_file_under_it_and_check_catches_a_summary_edit(
) {
    let root = Root::scratch("one");
    let consumer = beacon(&root);

    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let text = read(&consumer.join(RULE));

    let loaded = headwater_yaml::load(front_matter(&text))
        .unwrap_or_else(|errors| panic!("the front matter loads: {errors:?}\n{text}"))
        .value;
    let members = loaded.as_map().expect("the front matter is a mapping");
    let apply_to = members
        .get("applyTo")
        .and_then(|node| node.value.as_scalar())
        .map(|scalar| scalar.text.clone())
        .unwrap_or_else(|| panic!("`applyTo` is a string\n{text}"));
    assert_eq!(apply_to, "src/api/**", "{text}");
    assert!(
        Pattern::new(&apply_to).matches("src/api/x.rs"),
        "`applyTo: {apply_to}` admits src/api/x.rs\n{text}"
    );
    assert!(
        !Pattern::new(&apply_to).matches("src/other/x.rs"),
        "`applyTo: {apply_to}` admits nothing outside src/api\n{text}"
    );
    assert!(
        members
            .get("headwater:generated")
            .and_then(|node| node.value.as_scalar())
            .is_some_and(|scalar| scalar.text.starts_with("agent_rules.")),
        "the marker is a front-matter member\n{text}"
    );

    assert!(
        text.contains(
            "The rules every Beacon component that exposes an HTTP interface answers to."
        ),
        "the body carries the summary\n{text}"
    );
    assert!(
        text.contains("docs/standards/api-design.md"),
        "the body names the source\n{text}"
    );
    assert!(
        text.contains("](../../docs/standards/api-design.md)"),
        "the link is relative to the rule file\n{text}"
    );
    for heading in [
        "## Scope",
        "## Requirements",
        "## Conformance",
        "# API design",
    ] {
        assert!(
            !text.contains(heading),
            "the body points at the standard and copies none of it, and it holds `{heading}`\n{text}"
        );
    }
    assert!(text.len() < 600, "{} bytes\n{text}", text.len());
    assert!(
        !text.contains(UNACCEPTED),
        "the standard is accepted, so the pointer warns of nothing\n{text}"
    );

    let clean = run(&consumer, &["generate", "--check"]);
    assert_eq!(clean.code, Some(0), "{clean:?}");

    let standard = consumer.join("docs/standards/api-design.md");
    let edited = read(&standard).replace(
        "summary: The rules every Beacon component",
        "summary: The rules each Beacon component",
    );
    std::fs::write(&standard, edited).expect("the summary is edited");
    let stale = run(&consumer, &["generate", "--check"]);
    assert_eq!(stale.code, Some(1), "{stale:?}");
    assert!(stale.out.contains(RULE), "{stale:?}");

    let regenerated = run(&consumer, &["generate"]);
    assert_eq!(regenerated.code, Some(0), "{regenerated:?}");
    assert!(read(&consumer.join(RULE)).contains("The rules each Beacon component"));
    let current = run(&consumer, &["generate", "--check"]);
    assert_eq!(current.code, Some(0), "{current:?}");

    // The gate in its other two directions: a rule file that is gone, and one
    // edited by hand, are each stale, and each names the file.
    std::fs::remove_file(consumer.join(RULE)).expect("the rule file is removed");
    let missing = run(&consumer, &["generate", "--check"]);
    assert_eq!(missing.code, Some(1), "{missing:?}");
    assert!(missing.out.contains(RULE), "{missing:?}");
    let restored = run(&consumer, &["generate"]);
    assert_eq!(restored.code, Some(0), "{restored:?}");
    let rule = consumer.join(RULE);
    std::fs::write(
        &rule,
        read(&rule).replace("Read that document", "Skim that document"),
    )
    .expect("the rule file is edited by hand");
    let tampered = run(&consumer, &["generate", "--check"]);
    assert_eq!(tampered.code, Some(1), "{tampered:?}");
    assert!(tampered.out.contains(RULE), "{tampered:?}");
}

/// [`PROJECTION`] at a `per_file` a copied section fits, and with
/// `copy_section: Requirements` (#2465, HW-DR-0174).
const COPYING: &str = "    - kind: agent_rules\n      for: [standards]\n      output: \".github/instructions/{name}.instructions.md\"\n      budget: {per_file: 2048, aggregate: 8192}\n      copy_section: Requirements\n";

/// The bytes of the section of `source` that opens at the heading line
/// `heading` and runs to the line `next`, or to the end, with the white space
/// at its end removed. Taken from the file as written, so that a copy which
/// rewrote one byte fails the comparison.
fn section_of<'a>(source: &'a str, heading: &str, next: Option<&str>) -> &'a str {
    let start = source
        .find(&format!("\n{heading}\n"))
        .unwrap_or_else(|| panic!("the source holds `{heading}`\n{source}"))
        + 1;
    let end = match next {
        Some(next) => {
            start
                + source[start..]
                    .find(&format!("\n{next}\n"))
                    .unwrap_or_else(|| panic!("the source holds `{next}`\n{source}"))
                + 1
        }
        None => source.len(),
    };
    source[start..end].trim_end()
}

/// The pointer rule with `section` between its pointer sentence and its last
/// line, which is where HW-DR-0174 puts a copied section.
fn with_section(pointer: &str, section: &str) -> String {
    let last = "\n\nRead that document before you edit these files.\n";
    assert!(pointer.ends_with(last), "{pointer}");
    format!(
        "{}\n\n{section}{last}",
        &pointer[..pointer.len() - last.len()]
    )
}

/// Adds `copy_section: <name>` to the one projection of the overlay, and
/// resolves.
fn declare_section(consumer: &Path, name: &str) {
    let overlay = read(&consumer.join(".headwater/overlay.yml"));
    assert!(!overlay.contains("copy_section"), "{overlay}");
    let declared = format!(
        "{}\n      copy_section: {name}\n",
        overlay.trim_end_matches('\n')
    );
    write(&consumer.join(".headwater/overlay.yml"), &declared);
    let resolved = run(consumer, &["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "{resolved:?}");
}

/// HW-DR-0174 lets a projection copy one named section of each source into its
/// rule file. The defect HW-DR-0115 was written against is a copy that drifts
/// from its source, so the case holds the copy to the source's own bytes, and
/// holds an edit inside the section to `generate --check`. An edit outside the
/// section moves nothing, and a declaration that names no section writes the
/// pointer it wrote before the member existed.
#[test]
fn a_declared_section_is_copied_byte_for_byte_and_an_edit_inside_it_makes_the_rule_stale() {
    let root = Root::scratch("copy-section");
    let consumer = beacon_declaring(
        &root,
        &PROJECTION.replace("per_file: 600", "per_file: 2048"),
    );

    // Before the member: the pointer, and none of the standard's text.
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let pointer = read(&consumer.join(RULE));
    assert!(!pointer.contains("## Requirements"), "{pointer}");

    declare_section(&consumer, "Requirements");
    let stale = run(&consumer, &["generate", "--check"]);
    assert_eq!(
        stale.code,
        Some(1),
        "declaring the member moves the rule\n{stale:?}"
    );
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let text = read(&consumer.join(RULE));
    let source = read(&consumer.join("docs/standards/api-design.md"));
    let section = section_of(&source, "## Requirements", Some("## Conformance"));
    assert!(
        section.ends_with("a lost write and a duplicate one."),
        "the section runs through its third requirement\n{section}"
    );
    assert_eq!(
        text,
        with_section(&pointer, section),
        "the rule is the pointer with the section copied byte for byte"
    );
    for heading in ["## Scope", "## Conformance", "# API design"] {
        assert!(
            !text.contains(&format!("{heading}\n")),
            "the copy stops at its section, and it holds `{heading}`\n{text}"
        );
    }
    let clean = run(&consumer, &["generate", "--check"]);
    assert_eq!(clean.code, Some(0), "{clean:?}");

    // An edit outside the section moves no byte of the rule.
    let standard = consumer.join("docs/standards/api-design.md");
    std::fs::write(
        &standard,
        read(&standard).replace(
            "The internal queue protocol",
            "The internal message protocol",
        ),
    )
    .expect("the scope is edited");
    let unmoved = run(&consumer, &["generate", "--check"]);
    assert_eq!(unmoved.code, Some(0), "{unmoved:?}");

    // An edit of one word inside the section makes the rule stale.
    std::fs::write(
        &standard,
        read(&standard).replace(
            "A caller reads a code and never a message.",
            "A caller reads a code and never the message.",
        ),
    )
    .expect("the section is edited");
    let stale = run(&consumer, &["generate", "--check"]);
    assert_eq!(stale.code, Some(1), "{stale:?}");
    assert!(stale.out.contains(RULE), "{stale:?}");
    let regenerated = run(&consumer, &["generate"]);
    assert_eq!(regenerated.code, Some(0), "{regenerated:?}");
    assert!(
        read(&consumer.join(RULE)).contains("A caller reads a code and never the message."),
        "the regenerated rule carries the edit"
    );
    let current = run(&consumer, &["generate", "--check"]);
    assert_eq!(current.code, Some(0), "{current:?}");

    // A hand edit of the copy in the rule file is stale too, so the copy
    // cannot be changed anywhere but in its source.
    let rule = consumer.join(RULE);
    std::fs::write(
        &rule,
        read(&rule).replace("is paginated", "is usually paginated"),
    )
    .expect("the copy is edited by hand");
    let tampered = run(&consumer, &["generate", "--check"]);
    assert_eq!(tampered.code, Some(1), "{tampered:?}");
    assert!(tampered.out.contains(RULE), "{tampered:?}");
}

/// The copied section counts against `per_file` as every other byte of the
/// rule does, so a section that takes the rule past it withholds the rule, and
/// the finding and the report name the section as a layer to trim.
#[test]
fn a_copied_section_past_per_file_withholds_the_rule_and_names_the_section() {
    let root = Root::scratch("copy-section-over");
    let consumer = beacon_declaring(&root, &COPYING.replace("per_file: 2048", "per_file: 600"));

    let checked = run(&consumer, &["check"]);
    let found = budget_findings(&checked);
    assert_eq!(found.len(), 1, "one per-file finding\n{checked:?}");
    for named in [RULE, "`Requirements` section"] {
        assert!(
            found[0].contains(named),
            "the per-file finding names `{named}`\n{checked:?}"
        );
    }

    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    assert!(!consumer.join(RULE).exists(), "{generated:?}");
    let reported = verdict_of(&generated.out, RULE).join("\n");
    assert!(
        reported.contains("`Requirements` section"),
        "the report names the section\n{generated:?}"
    );
}

/// The copied sections count against `aggregate` too: an aggregate one byte
/// short of the two rules with their sections prunes one of them, and the
/// finding states the total with both sections in it.
#[test]
fn copied_sections_count_against_the_aggregate() {
    let root = Root::scratch("copy-section-aggregate");
    let consumer = beacon_declaring(&root, COPYING);
    govern(&consumer.join("docs/standards/logging-baseline.md"));
    const LOGGING: &str = ".github/instructions/logging-baseline.instructions.md";
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let sizes: Vec<u64> = [RULE, LOGGING]
        .iter()
        .map(|path| {
            let text = read(&consumer.join(path));
            assert!(text.contains("## Requirements\n"), "{path} copies\n{text}");
            text.len() as u64
        })
        .collect();
    let total = sizes[0] + sizes[1];
    rebudget(&consumer, 2048, total - 1);

    let checked = run(&consumer, &["check"]);
    let found = budget_findings(&checked);
    assert!(
        found
            .iter()
            .any(|finding| finding.contains(&format!("holds rules of {total} bytes together"))),
        "the aggregate finding counts both sections\n{checked:?}"
    );
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let written = [RULE, LOGGING]
        .iter()
        .filter(|path| consumer.join(path).exists())
        .count();
    assert_eq!(written, 1, "the prune withholds one rule\n{generated:?}");
}

/// A source with no section of the declared name gets the pointer rule byte for
/// byte, and the run names it and still passes, because the file is written.
#[test]
fn a_source_with_no_such_section_gets_the_pointer_alone_and_the_run_names_it() {
    let root = Root::scratch("copy-section-lacking");
    let consumer = beacon_declaring(
        &root,
        &PROJECTION.replace("per_file: 600", "per_file: 2048"),
    );
    govern(&consumer.join("docs/standards/logging-baseline.md"));
    const LOGGING: &str = ".github/instructions/logging-baseline.instructions.md";

    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let pointer = read(&consumer.join(LOGGING));
    let api_pointer = read(&consumer.join(RULE));

    declare_section(&consumer, "Conformance");
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    assert_eq!(
        read(&consumer.join(LOGGING)),
        pointer,
        "the logging baseline has no Conformance section, so its rule is the pointer"
    );
    let source = read(&consumer.join("docs/standards/api-design.md"));
    assert_eq!(
        read(&consumer.join(RULE)),
        with_section(&api_pointer, section_of(&source, "## Conformance", None)),
        "the API design rule holds its Conformance section, to the end of the body"
    );
    let named = generated
        .out
        .lines()
        .chain(generated.err.lines())
        .any(|line| line.contains("logging-baseline.md"))
        && format!("{}{}", generated.out, generated.err)
            .contains("no section headed `Conformance`");
    assert!(
        named,
        "the run names the source and the section\n{generated:?}"
    );
    let checked = run(&consumer, &["generate", "--check"]);
    assert_eq!(checked.code, Some(0), "{checked:?}");
}

/// The Claude Code form renders its body the way the Copilot form does, so the
/// member copies the section there too.
#[test]
fn a_claude_code_rule_copies_the_declared_section_too() {
    let root = Root::scratch("copy-section-claude");
    let consumer = beacon_declaring(
        &root,
        &CLAUDE_PROJECTION.replace("per_file: 600", "per_file: 2048"),
    );
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let pointer = read(&consumer.join(CLAUDE_RULE));
    declare_section(&consumer, "Requirements");
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let source = read(&consumer.join("docs/standards/api-design.md"));
    assert_eq!(
        read(&consumer.join(CLAUDE_RULE)),
        with_section(
            &pointer,
            section_of(&source, "## Requirements", Some("## Conformance"))
        )
    );
}

/// Resolves `destination`, written in a file at `from`, to a path relative to
/// `root`, the way a renderer does: its fragment dropped, and each `..`
/// removing one directory.
fn resolved_from(from: &str, destination: &str) -> String {
    let path = destination.split('#').next().expect("a destination");
    let mut parts: Vec<&str> = from.split('/').collect();
    parts.pop();
    for part in path.split('/') {
        match part {
            ".." => {
                parts.pop().expect("the destination stays inside the root");
            }
            "." | "" => {}
            other => parts.push(other),
        }
    }
    parts.join("/")
}

/// A relative link in a copied section is written from the source's directory,
/// and the rule file is in another one. HW-DR-0174 rewrites each relative
/// destination so it resolves from the rule file, writes a fragment alone as
/// the source plus the fragment, writes a reference link whose definition may
/// be outside the section as an inline one, and leaves an external one as it
/// is.
#[test]
fn a_relative_link_in_a_copied_section_resolves_from_the_rule_file() {
    let root = Root::scratch("copy-section-links");
    let consumer = beacon_declaring(&root, COPYING);
    let standard = consumer.join("docs/standards/api-design.md");
    let text = read(&standard)
        .replace(
            "breaks when somebody improves the wording.",
            "breaks when somebody improves the wording. See [the logging baseline](logging-baseline.md#scope), [the scope](#scope), [the baseline][baseline] and [RFC 9110](https://www.rfc-editor.org/rfc/rfc9110).",
        )
        .replace(
            "because no relation in this taxonomy carries a deviation.",
            "because no relation in this taxonomy carries a deviation.\n\n[baseline]: ./logging-baseline.md",
        );
    std::fs::write(&standard, text).expect("the links are written");

    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let rule = read(&consumer.join(RULE));
    for (link, destination) in [
        (
            "[the logging baseline](../../docs/standards/logging-baseline.md#scope)",
            "../../docs/standards/logging-baseline.md#scope",
        ),
        (
            "[the scope](../../docs/standards/api-design.md#scope)",
            "../../docs/standards/api-design.md#scope",
        ),
        (
            "[the baseline](../../docs/standards/logging-baseline.md)",
            "../../docs/standards/logging-baseline.md",
        ),
    ] {
        assert!(rule.contains(link), "the rule holds `{link}`\n{rule}");
        let target = resolved_from(RULE, destination);
        assert!(
            consumer.join(&target).is_file(),
            "`{destination}` resolves from the rule file to `{target}`, which exists"
        );
    }
    assert!(
        rule.contains("[RFC 9110](https://www.rfc-editor.org/rfc/rfc9110)"),
        "an external link is left as written\n{rule}"
    );
    assert!(
        !rule.contains("](logging-baseline.md"),
        "no destination is left relative to the source\n{rule}"
    );
    let clean = run(&consumer, &["generate", "--check"]);
    assert_eq!(clean.code, Some(0), "{clean:?}");
}

/// A source whose name holds an unbalanced `]` keeps one link in the pointer
/// of its rule file and in the row of a per-directory `AGENTS.md`, because
/// both escape the label as a shelf index escapes its link text (#2551).
#[test]
fn a_bracket_in_the_name_of_a_source_is_escaped_in_the_rule_pointer_and_the_agents_row() {
    let named = |consumer: &Path| {
        let standard = consumer.join("docs/standards/api-design.md");
        let text = read(&standard);
        assert!(text.starts_with("---\n"), "{text}");
        std::fs::write(
            &standard,
            text.replacen("---\n", "---\ntitle: \"Retries ] and [ backoff\"\n", 1),
        )
        .expect("the title is written");
    };

    let root = Root::scratch("escaped-label-rule");
    let consumer = beacon(&root);
    named(&consumer);
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let rule = read(&consumer.join(RULE));
    assert!(
        rule.contains(
            "\n[Retries \\] and \\[ backoff](../../docs/standards/api-design.md) (`docs/standards/api-design.md`) governs these files."
        ),
        "the pointer escapes its label\n{rule}"
    );
    let clean = run(&consumer, &["generate", "--check"]);
    assert_eq!(clean.code, Some(0), "{clean:?}");

    let root = Root::scratch("escaped-label-agents");
    let consumer = beacon_declaring(&root, AGENTS_PROJECTION);
    named(&consumer);
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let agents = read(&consumer.join(API_AGENTS));
    assert!(
        agents.contains(
            "- [Retries \\] and \\[ backoff](../../docs/standards/api-design.md) (`docs/standards/api-design.md`) governs `src/api/**`."
        ),
        "the row escapes its label\n{agents}"
    );
    let clean = run(&consumer, &["generate", "--check"]);
    assert_eq!(clean.code, Some(0), "{clean:?}");
}

/// An escaped destination and an `<a href>` in a copied section resolve from
/// the rule file as a plain Markdown link does, and a CRLF source is copied
/// with the LF line ends of the rest of the rule file (HW-DR-0174, #2496).
#[test]
fn a_copied_section_rewrites_an_escaped_and_an_html_link_and_writes_lf_from_a_crlf_source() {
    let root = Root::scratch("copy-section-escaped-html-crlf");
    let consumer = beacon_declaring(&root, COPYING);
    let standard = consumer.join("docs/standards/api-design.md");
    let text = read(&standard)
        .replace(
            "breaks when somebody improves the wording.",
            "breaks when somebody improves the wording. See [the baseline](logging\\-baseline.md#scope) and <a href=\"logging-baseline.md\">the baseline</a>.",
        )
        .replace("\r\n", "\n")
        .replace('\n', "\r\n");
    std::fs::write(&standard, text).expect("the links are written with CRLF");

    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let rule = read(&consumer.join(RULE));
    assert!(
        !rule.contains('\r'),
        "the rule file is written with LF alone\n{rule:?}"
    );
    for (written, destination) in [
        (
            "[the baseline](../../docs/standards/logging-baseline.md#scope)",
            "../../docs/standards/logging-baseline.md#scope",
        ),
        (
            "<a href=\"../../docs/standards/logging-baseline.md\">the baseline</a>",
            "../../docs/standards/logging-baseline.md",
        ),
    ] {
        assert!(rule.contains(written), "the rule holds `{written}`\n{rule}");
        let target = resolved_from(RULE, destination);
        assert!(
            consumer.join(&target).is_file(),
            "`{destination}` resolves from the rule file to `{target}`, which exists"
        );
    }
    assert!(
        !rule.contains("](logging\\-baseline.md") && !rule.contains("href=\"logging-baseline.md"),
        "no destination is left relative to the source\n{rule}"
    );
    assert!(
        !format!("{}{}", generated.out, generated.err).contains("leaves it as written"),
        "no link is named as left, because each one is rewritten\n{generated:?}"
    );
    let clean = run(&consumer, &["generate", "--check"]);
    assert_eq!(clean.code, Some(0), "{clean:?}");
}

/// A relative destination that the emitter cannot rewrite is named, one line
/// for each, with the source and the link, and the run still passes because
/// the rule file is written (HW-DR-0174, #2496).
#[test]
fn a_relative_link_the_copy_cannot_rewrite_is_named_with_its_source() {
    let root = Root::scratch("copy-section-left-link");
    let consumer = beacon_declaring(&root, COPYING);
    let standard = consumer.join("docs/standards/api-design.md");
    let text = read(&standard).replace(
        "breaks when somebody improves the wording.",
        "breaks when somebody improves the wording. See <a href=\"logging-baseline.md?a=1&amp;b=2\">the baseline</a>.",
    );
    std::fs::write(&standard, text).expect("the link is written");

    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let both = format!("{}{}", generated.out, generated.err);
    // The report names what it did not write on one line and why on the
    // next, so the link's line follows the line that names its source.
    let lines: Vec<&str> = both.lines().collect();
    let named: Vec<usize> = (1..lines.len())
        .filter(|&at| lines[at].contains("leaves it as written"))
        .collect();
    assert_eq!(named.len(), 1, "one line names the link\n{generated:?}");
    assert!(
        lines[named[0] - 1].contains("agent_rules docs/standards/api-design.md")
            && lines[named[0]].contains("`href=\"logging-baseline.md?a=1&amp;b=2\"`"),
        "the report names the source and the link\n{generated:?}"
    );
    let checked = run(&consumer, &["generate", "--check"]);
    assert_eq!(checked.code, Some(0), "{checked:?}");
}

#[test]
fn a_standard_with_no_governs_edge_gets_no_rule_file() {
    let root = Root::scratch("ungoverned");
    let consumer = beacon(&root);
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    assert!(consumer.join(RULE).is_file(), "{generated:?}");
    let ungoverned = consumer.join(".github/instructions/logging-baseline.instructions.md");
    assert!(
        !ungoverned.exists(),
        "logging-baseline.md governs nothing, so no edit should load a rule for it"
    );
}

#[test]
fn two_sources_with_one_file_stem_write_neither_rule_file_and_say_why() {
    let root = Root::scratch("collision");
    let consumer = beacon(&root);
    let second = consumer.join("docs/standards/v2/api-design.md");
    write(
        &second,
        &read(&consumer.join("docs/standards/api-design.md"))
            .replace("id: SCR-STD-api-design", "id: SCR-STD-api-design-v2"),
    );

    // A fresh tree, with no copy of the rule an earlier run wrote: the
    // failure is the collision itself and not a stale file (#2462,
    // HW-DR-0171).
    let generated = run(&consumer, &["generate"]);
    let checked = run(&consumer, &["generate", "--check"]);
    assert!(
        !consumer.join(RULE).exists(),
        "two standards named api-design.md own one rule path, and neither may overwrite the other\n{generated:?}"
    );
    for ran in [&checked, &generated] {
        assert_eq!(
            ran.code,
            Some(1),
            "two sources get no rule file, so the run fails rather than staying green\n{ran:?}"
        );
        for named in [
            "docs/standards/api-design.md",
            "docs/standards/v2/api-design.md",
        ] {
            assert!(
                ran.err.contains(named),
                "the closing sentence names `{named}`\n{ran:?}"
            );
        }
        assert!(
            !ran.err.contains("Run `headwater generate`"),
            "a second run fails the same way, so the remedy is not to run it\n{ran:?}"
        );
    }
    let printed = format!("{}{}", generated.out, generated.err);
    for named in [
        "docs/standards/api-design.md",
        "docs/standards/v2/api-design.md",
        "HW-DR-0115",
        RULE,
    ] {
        assert!(
            printed.contains(named),
            "the refusal names `{named}`\n{generated:?}"
        );
    }
    // Every other source is still written: one collision does not cost the
    // rest of the rule files.
    govern(&consumer.join("docs/standards/logging-baseline.md"));
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(1), "{generated:?}");
    assert!(
        consumer
            .join(".github/instructions/logging-baseline.instructions.md")
            .is_file(),
        "a source with a path of its own is written beside the collision\n{generated:?}"
    );
}

/// The case of #2462: two sources with one stem in two folders. `{folder}`
/// gives each a path of its own, so both are written and the gate is green
/// (HW-DR-0171).
#[test]
fn two_sources_with_one_stem_in_two_folders_write_two_files_under_folder() {
    let root = Root::scratch("folder");
    let consumer = beacon_declaring(
        &root,
        &PROJECTION.replace(
            "{name}.instructions.md",
            "hw-{folder}-{name}.instructions.md",
        ),
    );
    let standard = read(&consumer.join("docs/standards/api-design.md"));
    for folder in ["a", "b"] {
        write(
            &consumer.join(format!("docs/standards/{folder}/technical.md")),
            &standard.replace(
                "id: SCR-STD-api-design",
                &format!("id: SCR-STD-technical-{folder}"),
            ),
        );
    }

    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    for (path, source) in [
        (
            ".github/instructions/hw-a-technical.instructions.md",
            "docs/standards/a/technical.md",
        ),
        (
            ".github/instructions/hw-b-technical.instructions.md",
            "docs/standards/b/technical.md",
        ),
        (
            ".github/instructions/hw-standards-api-design.instructions.md",
            "docs/standards/api-design.md",
        ),
    ] {
        let text = read(&consumer.join(path));
        assert!(
            text.contains(&format!("(`{source}`)")),
            "{path} points at {source}\n{text}"
        );
    }
    let checked = run(&consumer, &["generate", "--check"]);
    assert_eq!(checked.code, Some(0), "{checked:?}");

    // `generated.marker.unclaimed` in `check` claims the paths the plan
    // writes, and reads the rule directory once it is a corpus root. A copy
    // at a path no source fills is the control that the rule reads at all.
    let declaration = consumer.join(".headwater/taxonomy.yml");
    write(
        &declaration,
        &read(&declaration).replace(
            "corpus:\n  root: docs\n",
            "corpus:\n  roots:\n    - docs\n    - .github\n",
        ),
    );
    let resolved = run(&consumer, &["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "{resolved:?}");
    let unclaimed = |ran: &Ran| -> Vec<String> {
        ran.out
            .lines()
            .filter(|line| line.trim().starts_with("generated.marker.unclaimed"))
            .map(str::to_string)
            .collect()
    };
    let linted = run(&consumer, &["check"]);
    assert_eq!(unclaimed(&linted), Vec::<String>::new(), "{linted:?}");
    std::fs::copy(
        consumer.join(".github/instructions/hw-a-technical.instructions.md"),
        consumer.join(".github/instructions/hw-c-technical.instructions.md"),
    )
    .expect("the control is copied");
    let linted = run(&consumer, &["check"]);
    assert_eq!(unclaimed(&linted).len(), 1, "{linted:?}");
    assert!(linted.out.contains("hw-c-technical"), "{linted:?}");
    std::fs::remove_file(consumer.join(".github/instructions/hw-c-technical.instructions.md"))
        .expect("the control is removed");

    // `{name}` alone puts both on one path again, and the gate is red.
    redeclare(&consumer, &format!("add_to:\n  projections:\n{PROJECTION}"));
    let checked = run(&consumer, &["generate", "--check"]);
    assert_eq!(checked.code, Some(1), "{checked:?}");
    assert!(
        checked.err.contains("docs/standards/a/technical.md")
            && checked.err.contains("docs/standards/b/technical.md"),
        "{checked:?}"
    );
}

/// `{id}` names each source by its identifier, which two sources never share
/// (HW-DR-0171).
#[test]
fn an_output_that_names_the_identifier_writes_one_file_for_each_source_with_one_stem() {
    let root = Root::scratch("id");
    let consumer = beacon_declaring(
        &root,
        &PROJECTION.replace("{name}.instructions.md", "hw-{id}.instructions.md"),
    );
    write(
        &consumer.join("docs/standards/v2/api-design.md"),
        &read(&consumer.join("docs/standards/api-design.md"))
            .replace("id: SCR-STD-api-design", "id: SCR-STD-api-design-v2"),
    );
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    for (path, source) in [
        (
            ".github/instructions/hw-SCR-STD-api-design.instructions.md",
            "docs/standards/api-design.md",
        ),
        (
            ".github/instructions/hw-SCR-STD-api-design-v2.instructions.md",
            "docs/standards/v2/api-design.md",
        ),
    ] {
        let text = read(&consumer.join(path));
        assert!(
            text.contains(&format!("(`{source}`)")),
            "{path} points at {source}\n{text}"
        );
    }
    let checked = run(&consumer, &["generate", "--check"]);
    assert_eq!(checked.code, Some(0), "{checked:?}");

    // A source whose identifier is not one file name cannot fill `{id}`: it
    // gets no file, the run fails and names it, and every other source is
    // written. A document with no identifier is no node of the graph, so it
    // has no `governs` edge and is no source at all.
    let third = consumer.join("docs/standards/v3/api-design.md");
    write(
        &third,
        &read(&consumer.join("docs/standards/api-design.md"))
            .replace("id: SCR-STD-api-design\n", "id: SCR-STD-api/v3\n"),
    );
    let generated = run(&consumer, &["generate"]);
    let checked = run(&consumer, &["generate", "--check"]);
    for ran in [&generated, &checked] {
        assert_eq!(ran.code, Some(1), "{ran:?}");
        assert!(
            ran.err.contains("`docs/standards/v3/api-design.md`"),
            "the closing sentence names the source\n{ran:?}"
        );
        assert!(
            ran.out
                .contains("`SCR-STD-api/v3`, which is not one file name"),
            "the unwritten line says why\n{ran:?}"
        );
    }
    assert!(
        consumer
            .join(".github/instructions/hw-SCR-STD-api-design-v2.instructions.md")
            .is_file(),
        "{generated:?}"
    );
}

/// One source on a path that two declarations name is one source with no
/// file, and the closing sentence counts and names it once: `{name}` and
/// `{id}` agree for a source whose stem is its identifier (HW-DR-0171).
#[test]
fn a_source_two_declarations_put_on_one_path_is_counted_once() {
    let root = Root::scratch("counted-once");
    let by_id = PROJECTION.replace("{name}.instructions.md", "{id}.instructions.md");
    let consumer = beacon_declaring(&root, &format!("{PROJECTION}{by_id}"));
    write(
        &consumer.join("docs/standards/v2/SCR-STD-api-design-v2.md"),
        &read(&consumer.join("docs/standards/api-design.md"))
            .replace("id: SCR-STD-api-design", "id: SCR-STD-api-design-v2"),
    );
    let generated = run(&consumer, &["generate"]);
    let checked = run(&consumer, &["generate", "--check"]);
    for ran in [&generated, &checked] {
        assert_eq!(ran.code, Some(1), "{ran:?}");
        assert!(
            ran.err.contains("gives 1 source no rule path of its own"),
            "one source, counted once\n{ran:?}"
        );
        assert_eq!(
            ran.err
                .matches("`docs/standards/v2/SCR-STD-api-design-v2.md`")
                .count(),
            1,
            "the source is named once\n{ran:?}"
        );
    }
    assert!(
        !consumer
            .join(".github/instructions/SCR-STD-api-design-v2.instructions.md")
            .exists(),
        "{generated:?}"
    );
    assert!(
        consumer.join(RULE).is_file()
            && consumer
                .join(".github/instructions/SCR-STD-api-design.instructions.md")
                .is_file(),
        "every other source is written under both declarations\n{generated:?}"
    );
}

/// A placeholder the emitter cannot fill is refused before a lock is written,
/// and never written into a file name as text (HW-DR-0171).
#[test]
fn an_output_with_a_placeholder_the_emitter_cannot_fill_is_refused_by_resolve_and_names_the_declaration(
) {
    let root = Root::scratch("component");
    let consumer = beacon(&root);
    write(
        &consumer.join(".headwater/overlay.yml"),
        &format!(
            "add:\n  identifier_schemes.standard_id.namespace: SCR\n  identifier_schemes.functional_spec_id.namespace: SCR\n  identifier_schemes.technical_spec_id.namespace: SCR\n  identifier_schemes.decision_id.namespace: SCR\nadd_to:\n  projections:\n{}",
            PROJECTION.replace("{name}.instructions.md", "{component}-{name}.instructions.md")
        ),
    );
    let resolved = run(&consumer, &["taxonomy", "resolve"]);
    assert_ne!(resolved.code, Some(0), "{resolved:?}");
    let printed = format!("{}{}", resolved.out, resolved.err);
    for named in [
        "projections.",
        ".output",
        "`{component}`",
        "`{folder}`",
        "`{id}`",
    ] {
        assert!(
            printed.contains(named),
            "the refusal names {named}\n{resolved:?}"
        );
    }
}

/// Two `agent_rules` declarations with different templates can still meet on
/// one path: `{name}.instructions.md` over `api-design.md` and `{name}.md` over
/// `api-design.instructions.md` both name [`RULE`]. Neither writes it, and the
/// plan does not both write and prune it, which is what made `generate` and
/// `generate --check` disagree for ever (#2111). The copy that a run before the
/// paths met wrote is stale, and the write removes it, as it removes a rule
/// the budget withholds.
#[test]
fn two_declarations_whose_templates_meet_on_one_path_write_neither_and_generate_then_check_agree() {
    let root = Root::scratch("templates-meet");
    let second = PROJECTION
        .replace("{name}.instructions.md", "{name}.md")
        .replace("aggregate: 8192", "aggregate: 1000");
    let consumer = beacon_declaring(&root, &format!("{PROJECTION}{second}"));
    // Before the second source exists, only the first template names RULE.
    let before = run(&consumer, &["generate"]);
    assert!(consumer.join(RULE).exists(), "{before:?}");
    write(
        &consumer.join("docs/standards/api-design.instructions.md"),
        &read(&consumer.join("docs/standards/api-design.md")).replace(
            "id: SCR-STD-api-design",
            "id: SCR-STD-api-design-instructions",
        ),
    );
    let stale = run(&consumer, &["generate", "--check"]);
    assert_eq!(
        stale.code,
        Some(1),
        "the copy at {RULE} is stale once two declarations name it\n{stale:?}"
    );

    let generated = run(&consumer, &["generate"]);
    assert!(
        !consumer.join(RULE).exists(),
        "two declarations name {RULE}, neither may write it, and the earlier copy is removed\n{generated:?}"
    );
    let printed = format!("{}{}", generated.out, generated.err);
    // An unwritten path prints on one line and its reason on the next.
    let lines: Vec<&str> = printed.lines().collect();
    let at = format!("agent_rules {RULE}");
    let line = lines
        .windows(2)
        .find(|pair| pair[0].trim() == at && pair[1].contains("`projections."))
        .map(|pair| pair[1])
        .unwrap_or_else(|| panic!("no reason under {RULE} names the declarations\n{generated:?}"));
    let indices: Vec<&str> = line
        .split("`projections.")
        .skip(1)
        .filter_map(|rest| rest.split('`').next())
        .collect();
    assert_eq!(indices.len(), 2, "two indices: {line}");
    assert_ne!(indices[0], indices[1], "two declarations: {line}");
    assert_eq!(
        printed.matches(line).count(),
        1,
        "the shared path is reported once, not once per declaration\n{generated:?}"
    );

    assert_eq!(
        generated.code,
        Some(1),
        "the sources on the shared path get no file, so the write fails too\n{generated:?}"
    );
    let checked = run(&consumer, &["generate", "--check"]);
    assert_eq!(
        checked.code,
        Some(1),
        "generate and generate --check agree straight after: both fail, and on the same sources\n{checked:?}"
    );
    assert_eq!(
        checked.err, generated.err,
        "the two runs end on one sentence"
    );
    for source in [
        "docs/standards/api-design.md",
        "docs/standards/api-design.instructions.md",
    ] {
        assert!(checked.err.contains(source), "{source}\n{checked:?}");
    }
}

#[test]
fn a_document_on_a_shelf_the_for_does_not_name_gets_no_rule_file() {
    let root = Root::scratch("other-shelf");
    let consumer = beacon(&root);
    govern(&consumer.join("docs/component-specs/signing/functional.md"));
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    assert!(consumer.join(RULE).is_file(), "{generated:?}");
    assert!(
        !consumer
            .join(".github/instructions/functional.instructions.md")
            .exists(),
        "the functional spec governs src/api, and the declaration's `for` names only `standards`"
    );
}

/// A pattern that opens with `@` is a YAML reserved indicator when it is not
/// quoted, and one that opens with `*` is an alias, so a
/// harness that parses the front matter would read no `applyTo` at all. The
/// third `governs` target is one anchor over two patterns that the first two
/// already declare, so each pattern appears once, at its first declaration.
#[test]
fn an_apply_to_that_opens_with_a_yaml_indicator_still_loads_and_holds_every_pattern_in_declared_order(
) {
    let root = Root::scratch("star");
    let consumer = beacon(&root);
    let standard = consumer.join("docs/standards/api-design.md");
    std::fs::write(
        &standard,
        read(&standard).replacen(
            "  governs:\n    - src/api/**\n",
            "  governs:\n    - \"@generated/**\"\n    - src/api/**\n    - [\"src/api/**\", \"@generated/**\"]\n",
            1,
        ),
    )
    .expect("the standard is rewritten");
    write(&consumer.join("@generated/y.rs"), "fn y() {}\n");

    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let text = read(&consumer.join(RULE));
    let loaded = headwater_yaml::load(front_matter(&text))
        .unwrap_or_else(|errors| panic!("the front matter loads: {errors:?}\n{text}"))
        .value;
    let apply_to = loaded
        .as_map()
        .and_then(|members| members.get("applyTo"))
        .and_then(|node| node.value.as_scalar())
        .map(|scalar| scalar.text.clone())
        .unwrap_or_else(|| panic!("`applyTo` is a string\n{text}"));
    assert_eq!(apply_to, "@generated/**,src/api/**", "{text}");
    let patterns: Vec<Pattern> = apply_to.split(',').map(Pattern::new).collect();
    for admitted in ["@generated/y.rs", "src/api/x.rs"] {
        assert!(
            patterns.iter().any(|pattern| pattern.matches(admitted)),
            "`applyTo: {apply_to}` admits {admitted}\n{text}"
        );
    }
}

/// Both verbs on a fresh tree fail on the one `agent_rules` declaration that
/// `output` gives no path for each source, and the closing sentence names it
/// and not a source (#2500). The tree must hold no rule file of an earlier
/// run: that file would be an orphan, which fails the run for another reason.
fn fails_naming_the_declaration(consumer: &Path, output: &str) -> Ran {
    let generated = run(consumer, &["generate"]);
    let checked = run(consumer, &["generate", "--check"]);
    for ran in [&generated, &checked] {
        assert_eq!(
            ran.code,
            Some(1),
            "no source gets a rule file, so the run fails\n{ran:?}"
        );
        for named in [
            format!("`projections.{}` ({output})", declared_at(consumer, output)),
            "`{name}` or `{id}`".to_string(),
            "`{dir}/AGENTS.md`".to_string(),
        ] {
            assert!(
                ran.err.contains(&named),
                "the closing sentence names {named}\n{ran:?}"
            );
        }
        for absent in ["Run `headwater generate`", "no rule path of", "source"] {
            assert!(
                !ran.err.contains(absent),
                "the fault is in the declaration, so the sentence does not say {absent:?}\n{ran:?}"
            );
        }
    }
    generated
}

/// The index of the declaration with `output`, counted over the `kind:` lines
/// of the `projections` block of the resolved lock.
fn declared_at(consumer: &Path, output: &str) -> usize {
    let lock = read(&consumer.join(".headwater/taxonomy.lock"));
    let block = lock
        .split_once("\n  projections:\n")
        .expect("the lock declares projections")
        .1;
    let before = block
        .split_once(output)
        .expect("the lock holds the output")
        .0;
    before.matches("- kind:").count() - 1
}

#[test]
fn an_output_with_no_name_placeholder_is_refused_and_writes_nothing() {
    let root = Root::scratch("no-name");
    let output = ".github/instructions/all.instructions.md";
    let consumer = beacon_declaring(
        &root,
        &format!("    - kind: agent_rules\n      for: [standards]\n      output: \"{output}\"\n      budget: {{per_file: 600, aggregate: 8192}}\n"),
    );
    // One standard governs a path, so the declaration has one source and
    // fails all the same: the next source would take the same file.
    let generated = fails_naming_the_declaration(&consumer, output);
    assert!(
        !consumer.join(output).exists(),
        "every source would own one path\n{generated:?}"
    );
    assert!(
        generated.out.contains("names no `{name}`"),
        "the refusal says why\n{generated:?}"
    );
}

/// The fault is in the declaration, so it fails with no source at all.
#[test]
fn an_output_with_no_name_placeholder_fails_where_no_document_is_a_source() {
    let root = Root::scratch("no-name-no-source");
    let output = ".github/instructions/all.instructions.md";
    let consumer = beacon_declaring(
        &root,
        &format!("    - kind: agent_rules\n      for: [decisions]\n      output: \"{output}\"\n      budget: {{per_file: 600, aggregate: 8192}}\n"),
    );
    fails_naming_the_declaration(&consumer, output);

    // The control: with a placeholder, a declaration with no source passes.
    let named = Root::scratch("name-no-source");
    let consumer = beacon_declaring(
        &named,
        "    - kind: agent_rules\n      for: [decisions]\n      output: \".github/instructions/{name}.instructions.md\"\n      budget: {per_file: 600, aggregate: 8192}\n",
    );
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    assert!(
        !consumer.join(".github/instructions").exists(),
        "no decision governs a path\n{generated:?}"
    );
}

/// A refused declaration costs no other projection its files, and a run with
/// a source that has no path of its own as well names both faults.
#[test]
fn a_refused_output_stops_no_other_rule_file_and_is_named_beside_an_unserved_source() {
    let root = Root::scratch("no-name-beside");
    let output = ".github/instructions/all.instructions.md";
    let consumer = beacon_declaring(
        &root,
        &format!("    - kind: agent_rules\n      for: [standards]\n      output: \"{output}\"\n      budget: {{per_file: 600, aggregate: 8192}}\n{PROJECTION}"),
    );
    let generated = fails_naming_the_declaration(&consumer, output);
    assert!(
        consumer.join(RULE).is_file(),
        "the other declaration is still written\n{generated:?}"
    );

    write(
        &consumer.join("docs/standards/v2/api-design.md"),
        &read(&consumer.join("docs/standards/api-design.md"))
            .replace("id: SCR-STD-api-design", "id: SCR-STD-api-design-v2"),
    );
    let both = run(&consumer, &["generate"]);
    assert_eq!(both.code, Some(1), "{both:?}");
    for named in [
        format!(
            "`projections.{}` ({output})",
            declared_at(&consumer, output)
        ),
        "`docs/standards/api-design.md`, `docs/standards/v2/api-design.md`".to_string(),
    ] {
        assert!(both.err.contains(&named), "{named}\n{both:?}");
    }
}

/// [AI integration](../../../../docs/spec/ai-integration.md): a pointer to a document that nobody accepted says so beside the
/// summary, because an agent that follows it must know before it reads.
#[test]
fn a_rule_file_for_an_unaccepted_source_says_that_nobody_accepted_it() {
    let root = Root::scratch("asserted");
    let consumer = beacon(&root);
    let standard = consumer.join("docs/standards/api-design.md");
    let text = read(&standard);
    assert!(text.contains("  warrant: accepted\n"), "{text}");
    std::fs::write(
        &standard,
        text.replacen("  warrant: accepted\n", "  warrant: asserted\n", 1)
            .replacen("  accepted_by: fixture-acceptor\n", "", 1),
    )
    .expect("the standard is rewritten");
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let rule = read(&consumer.join(RULE));
    assert!(
        rule.contains(UNACCEPTED),
        "the source's warrant is `asserted`, and the pointer does not say so\n{rule}"
    );
}

/// The standard that replaces the API design standard, and its path.
const SUCCESSOR: &str = "docs/standards/api-contract.md";

/// The summary of the API design standard, which states the replaced ruling.
const OLD_SUMMARY: &str =
    "The rules every Beacon component that exposes an HTTP interface answers to.";

/// The three forms of a rule file, each with the path the API design standard
/// owns in it. The two name forms copy the section `Requirements`.
const THREE_FORMS: &str = "    - kind: agent_rules\n      for: [standards]\n      output: \".github/instructions/{name}.instructions.md\"\n      budget: {per_file: 4096, aggregate: 65536}\n      copy_section: Requirements\n    - kind: agent_rules\n      for: [standards]\n      output: \".claude/rules/{name}.md\"\n      budget: {per_file: 4096, aggregate: 65536}\n      copy_section: Requirements\n    - kind: agent_rules\n      for: [standards]\n      output: \"{dir}/AGENTS.md\"\n      budget: {per_file: 4096, aggregate: 65536}\n";

/// Writes a second standard at [`SUCCESSOR`] that governs `src/api/**` too,
/// at `status`, with `relations` under its `relations` block. Its body holds
/// no text of the API design standard's `Requirements`.
fn succeed(consumer: &Path, status: &str, relations: &str) {
    write(
        &consumer.join(SUCCESSOR),
        &format!(
            "---\nid: SCR-STD-api-contract\nstatus: {status}\nstatus_since: 2026-03-01\nlast_verified: 2026-08-20\nsummary: The contract that every Beacon HTTP interface keeps.\nprovenance:\n  warrant: accepted\n  agency: human\n  accepted_by: fixture-acceptor\n  evidence_basis: unevidenced\nrelations:\n  governs:\n    - src/api/**\n{relations}---\n\n# API contract standard\n\n## Scope\n\nEvery HTTP interface.\n\n## Requirements\n\n### 1. The schema is published\n\nA caller reads it.\n\n## Conformance\n\nA test holds it.\n"
        ),
    );
}

/// What the `read` moment of the hook verb prints for a read of `path`.
fn hook_read(consumer: &Path, path: &str) -> String {
    hooked(consumer, "read", "Read", path)
}

/// What one moment of the hook verb prints for a call of `tool` on `path`.
fn hooked(consumer: &Path, moment: &str, tool: &str, path: &str) -> String {
    use crate::common::hooked::{path_with_the_binary, run_command, text};
    let payload = format!(
        "{{\"hook_event_name\":\"PreToolUse\",\"session_id\":\"s\",\"tool_name\":\"{tool}\",\"tool_input\":{{\"file_path\":\"{path}\"}}}}"
    );
    let output = run_command(
        consumer,
        &format!("headwater hook {moment}"),
        &payload,
        &path_with_the_binary(),
        &[],
        &[("HEADWATER_HOOK_ROOT", &consumer.display().to_string())],
    );
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    text(&output.stdout)
}

/// The line of `out` that opens with `path`, without its indent.
fn line_of<'a>(out: &'a str, path: &str) -> &'a str {
    out.split("\\n")
        .flat_map(str::lines)
        .map(str::trim)
        .find(|line| line.starts_with(path))
        .unwrap_or_else(|| panic!("a line opens with {path}\n{out}"))
}

/// The decisive case of #2775: a second standard replaces the API design
/// standard, and both govern `src/api/**`. When the supersession lands, every
/// surface that an agent reads says so.
///
/// `hook read` is the surface that a change to `Pointer::render` alone leaves
/// unmarked, because the hook composes its line from the JSON members.
#[test]
fn a_supersession_that_lands_marks_the_old_document_on_every_surface_an_agent_reads() {
    let root = Root::scratch("superseded");
    let consumer = beacon_declaring(&root, THREE_FORMS);
    succeed(&consumer, "current", "");
    let before = run(&consumer, &["generate"]);
    assert_eq!(before.code, Some(0), "{before:?}");
    let forms = [RULE, CLAUDE_RULE, API_AGENTS];
    for form in forms {
        let text = read(&consumer.join(form));
        assert!(text.contains(OLD_SUMMARY), "{form}\n{text}");
    }

    succeed(
        &consumer,
        "current",
        "  supersedes:\n    - SCR-STD-api-design\n",
    );
    let fixed = run(&consumer, &["check", "--fix"]);
    let old = read(&consumer.join("docs/standards/api-design.md"));
    assert!(
        old.contains("\nstatus: superseded\n") && old.contains("superseded_by"),
        "`check --fix` lands the supersession on the old document\n{old}\n{fixed:?}"
    );
    let stale = run(&consumer, &["generate", "--check"]);
    assert_eq!(stale.code, Some(1), "{stale:?}");
    for form in forms {
        assert!(
            verdict_of(&stale.out, form)
                .first()
                .is_some_and(|verdict| !verdict.contains("unchanged")),
            "`{form}` is stale once the supersession lands\n{stale:?}"
        );
    }
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    assert!(
        !generated.out.contains("has no section headed"),
        "a retired source is owed no section\n{generated:?}"
    );
    for form in forms {
        let text = read(&consumer.join(form));
        for held in ["`superseded`", SUCCESSOR, "docs/standards/api-design.md"] {
            assert!(text.contains(held), "`{form}` holds `{held}`\n{text}");
        }
        assert!(!text.contains(OLD_SUMMARY), "{form}\n{text}");
        assert!(
            !text.contains("Every error response carries a stable code"),
            "`{form}` copies no section of a retired source\n{text}"
        );
    }
    let rule = read(&consumer.join(RULE));
    assert!(
        rule.ends_with("Read the replacement before you edit these files.\n"),
        "the last line sends the agent to the replacement\n{rule}"
    );
    assert!(
        rule.contains("](../../docs/standards/api-contract.md)"),
        "the replacement is a link that resolves from the rule file\n{rule}"
    );
    // The rule of the live document keeps the section and the plain last line.
    let live = read(&consumer.join(".github/instructions/api-contract.instructions.md"));
    assert!(live.contains("The schema is published"), "{live}");
    assert!(
        live.ends_with("\n\nRead that document before you edit these files.\n"),
        "{live}"
    );

    let mark = format!("[superseded: replaced by SCR-STD-api-contract, {SUCCESSOR}]");
    for (moment, tool) in [("read", "Read"), ("write", "Edit")] {
        let out = hooked(&consumer, moment, tool, "src/api/x.rs");
        assert!(
            line_of(&out, "docs/standards/api-design.md").ends_with(&mark),
            "`hook {moment}` marks the old document\n{out}"
        );
        assert!(
            !line_of(&out, SUCCESSOR).contains('['),
            "the live document carries no mark\n{out}"
        );
        assert!(
            !out.contains(" () "),
            "a document with no name prints no empty brackets\n{out}"
        );
    }
    for arguments in [
        vec!["route", "--path", "src/api/x.rs"],
        vec!["explain", "src/api/x.rs"],
    ] {
        let ran = run(&consumer, &arguments);
        assert_eq!(ran.code, Some(0), "{ran:?}");
        assert!(
            ran.out
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .contains(&mark),
            "{arguments:?} marks the old document\n{}",
            ran.out
        );
    }

    let own = hook_read(&consumer, "docs/standards/api-design.md");
    assert!(own.contains(&mark), "{own}");
    let successor = hook_read(&consumer, SUCCESSOR);
    assert_eq!(successor, "", "a live document prints nothing");
}

/// Moves the API design standard to `status` by hand.
fn restate(consumer: &Path, status: &str) {
    let path = consumer.join("docs/standards/api-design.md");
    let text = read(&path);
    assert!(text.contains("\nstatus: current\n"), "{text}");
    write(
        &path,
        &text.replacen("\nstatus: current\n", &format!("\nstatus: {status}\n"), 1),
    );
}

/// The body of a rule file: what follows its front matter.
fn body(text: &str) -> &str {
    let after = front_matter(text).len() + "---\n".len() + "\n---\n\n".len();
    &text[after..]
}

/// The body of a rule file for each state of its source that is not a landed
/// supersession, in each of the three forms (#2775). A retired source keeps
/// its file, so that no governed path loses its rule in silence, and a draft
/// keeps its summary and its section.
#[test]
fn a_rule_file_says_that_a_retired_source_names_no_replacement_and_that_a_draft_is_not_live() {
    let root = Root::scratch("retired");
    let consumer = beacon_declaring(&root, THREE_FORMS);
    restate(&consumer, "deprecated");
    // The source lacks the section that two forms copy. A retired source is
    // owed none, and the draft below is.
    let standard = consumer.join("docs/standards/api-design.md");
    let heading = "\n## Requirements\n";
    let text = read(&standard);
    assert!(text.contains(heading), "{text}");
    write(&standard, &text.replacen(heading, "\n## Rules\n", 1));
    let lacks_it = |out: &str| {
        out.split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .contains("has no section headed `Requirements`")
    };
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    assert!(!lacks_it(&generated.out), "{generated:?}");
    for form in [RULE, CLAUDE_RULE] {
        assert_eq!(
            body(&read(&consumer.join(form))),
            "[SCR-STD-api-design](../../docs/standards/api-design.md) (`docs/standards/api-design.md`) no longer governs these files. Its state is `deprecated`, and no replacement in force is named.\n\nDo not take a rule for these files from that document.\n",
            "{form}"
        );
    }
    let entry = "- [SCR-STD-api-design](../../docs/standards/api-design.md) (`docs/standards/api-design.md`)";
    let agents = read(&consumer.join(API_AGENTS));
    assert!(
        agents.ends_with(&format!("{entry} no longer governs `src/api/**`. Its state is `deprecated`, and no replacement in force is named. Do not take a rule from that document.\n")),
        "{agents}"
    );

    write(
        &standard,
        &read(&standard).replacen("\nstatus: deprecated\n", "\nstatus: draft\n", 1),
    );
    let generated = run(&consumer, &["generate"]);
    assert!(lacks_it(&generated.out), "{generated:?}");
    write(
        &standard,
        &read(&standard).replacen("\n## Rules\n", heading, 1),
    );
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let unlive = format!("{OLD_SUMMARY} Its state is `draft`, which is not a live state.");
    for form in [RULE, CLAUDE_RULE] {
        let text = read(&consumer.join(form));
        assert!(
            text.contains(&format!(
                " governs these files. {unlive}\n\n## Requirements\n"
            )),
            "a draft keeps its summary and its section\n{text}"
        );
        assert!(
            text.ends_with("\n\nRead that document before you edit these files.\n"),
            "{text}"
        );
    }
    let agents = read(&consumer.join(API_AGENTS));
    assert!(
        agents.ends_with(&format!("{entry} governs `src/api/**`. {unlive}\n")),
        "{agents}"
    );
}

/// The successor has landed and `check --fix` has not run, so the old document
/// still states `current`. Its rule file redirects all the same, names no
/// state, and says that nobody accepted the replacement where that is so. The
/// replacement governs nothing here, so the old file is the one rule that
/// `src/api/` has (#2775).
#[test]
fn a_rule_file_redirects_once_the_edge_lands_and_warns_of_an_unaccepted_replacement() {
    let root = Root::scratch("one-sided");
    let consumer = beacon_declaring(&root, THREE_FORMS);
    succeed(
        &consumer,
        "current",
        "  supersedes:\n    - SCR-STD-api-design\n",
    );
    let successor = consumer.join(SUCCESSOR);
    write(
        &successor,
        &read(&successor)
            .replacen("  governs:\n    - src/api/**\n", "", 1)
            .replacen("  warrant: accepted\n", "  warrant: asserted\n", 1)
            .replacen("  accepted_by: fixture-acceptor\n", "", 1),
    );
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let redirect = "[SCR-STD-api-contract](../../docs/standards/api-contract.md) (`docs/standards/api-contract.md`, which no person has accepted) replaced it.";
    for form in [RULE, CLAUDE_RULE] {
        assert_eq!(
            body(&read(&consumer.join(form))),
            format!("[SCR-STD-api-design](../../docs/standards/api-design.md) (`docs/standards/api-design.md`) no longer governs these files. {redirect}\n\nRead the replacement before you edit these files.\n"),
            "{form}"
        );
    }
    let agents = read(&consumer.join(API_AGENTS));
    assert!(
        agents.ends_with(&format!(
            " no longer governs `src/api/**`. {redirect} Read the replacement in its place.\n"
        )),
        "{agents}"
    );

    // Two documents that divide one old rule are each named.
    let second = consumer.join("docs/standards/api-errors.md");
    write(
        &second,
        &read(&successor).replace("SCR-STD-api-contract", "SCR-STD-api-errors"),
    );
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let both = "[SCR-STD-api-contract](../../docs/standards/api-contract.md) (`docs/standards/api-contract.md`, which no person has accepted) and [SCR-STD-api-errors](../../docs/standards/api-errors.md) (`docs/standards/api-errors.md`, which no person has accepted) replaced it.";
    let text = read(&consumer.join(RULE));
    assert!(
        text.ends_with(&format!(
            " {both}\n\nRead the replacements before you edit these files.\n"
        )),
        "{text}"
    );
    let agents = read(&consumer.join(API_AGENTS));
    assert!(
        agents.ends_with(&format!(" {both} Read the replacements in its place.\n")),
        "{agents}"
    );
    write(
        &second,
        &read(&second).replacen(
            "relations:\n",
            "relations:\n  governs:\n    - docs/standards/api-design.md\n",
            1,
        ),
    );
    // The read hook names both too, and the document that governs the one read
    // comes after what the hook says of the document itself.
    let own = hook_read(&consumer, "docs/standards/api-design.md");
    let mark = "docs/standards/api-design.md [current: replaced by SCR-STD-api-contract, docs/standards/api-contract.md; SCR-STD-api-errors, docs/standards/api-errors.md]";
    let governed = "declares that it governs `docs/standards/api-design.md`";
    let at = |held: &str| {
        own.find(held)
            .unwrap_or_else(|| panic!("`{held}` in {own}"))
    };
    assert!(at(mark) < at(governed), "{own}");
    std::fs::remove_file(&second).expect("the second successor goes");

    // A draft successor replaces nothing, so the old rule stands whole.
    write(
        &successor,
        &read(&successor).replacen("\nstatus: current\n", "\nstatus: draft\n", 1),
    );
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let text = read(&consumer.join(RULE));
    assert!(
        text.contains(&format!(
            " governs these files. {OLD_SUMMARY}\n\n## Requirements\n"
        )),
        "{text}"
    );
}

/// A replacement can go out of force too, and then no document is left to
/// read in the place of the old one. The rule file names the replacement with
/// its state and sends the agent to neither (#2775). The replacement governs
/// nothing here, so no other rule file would say that it is out of force.
#[test]
fn a_rule_file_never_sends_an_agent_to_a_replacement_that_is_not_in_force() {
    let root = Root::scratch("dead-end");
    let consumer = beacon_declaring(&root, THREE_FORMS);
    succeed(
        &consumer,
        "current",
        "  supersedes:\n    - SCR-STD-api-design\n",
    );
    let fixed = run(&consumer, &["check", "--fix"]);
    let successor = consumer.join(SUCCESSOR);
    let text = read(&successor).replacen("  governs:\n    - src/api/**\n", "", 1);
    assert!(text.contains("\nstatus: current\n"), "{text}\n{fixed:?}");
    let last = consumer.join("docs/standards/api-errors.md");
    // The direct successor is deprecated, then it is replaced by a third
    // document that is deprecated. Last, that edge has landed alone, so the
    // direct successor still states a live state.
    let third = text
        .replace("SCR-STD-api-contract", "SCR-STD-api-errors")
        .replace("SCR-STD-api-design", "SCR-STD-api-contract")
        .replacen("\nstatus: current\n", "\nstatus: deprecated\n", 1);
    for (state, chained, note) in [
        ("deprecated", false, "whose state is `deprecated`"),
        ("superseded", true, "whose state is `superseded`"),
        ("current", true, "which another document replaced"),
    ] {
        write(
            &successor,
            &text.replacen("\nstatus: current\n", &format!("\nstatus: {state}\n"), 1),
        );
        if chained {
            write(&last, &third);
        }
        let generated = run(&consumer, &["generate"]);
        assert_eq!(generated.code, Some(0), "{generated:?}");
        let said = format!("Its state is `superseded`, and [SCR-STD-api-contract](../../{SUCCESSOR}) (`{SUCCESSOR}`, {note}) replaced it.");
        for form in [RULE, CLAUDE_RULE] {
            let rule = read(&consumer.join(form));
            assert!(
                rule.ends_with(&format!(" {said}\n\nNone of these documents is in force. Do not take a rule for these files from them.\n")),
                "{state}\n{rule}"
            );
        }
        let agents = read(&consumer.join(API_AGENTS));
        assert!(
            agents.ends_with(&format!(
                " {said} None of these documents is in force. Do not take a rule from them.\n"
            )),
            "{state}\n{agents}"
        );
        // The hook composes its words from the JSON, and `route` in the engine.
        let mark =
            format!("[superseded: replaced by SCR-STD-api-contract, {SUCCESSOR}, not in force]");
        let out = hooked(&consumer, "read", "Read", "src/api/x.rs");
        assert!(out.contains(&mark), "{state}\n{out}");
        let routed = run(&consumer, &["route", "--path", "src/api/x.rs"]);
        let words: Vec<&str> = routed.out.split_whitespace().collect();
        assert!(words.join(" ").contains(&mark), "{state}\n{routed:?}");
    }

    // Nobody accepted the replacement either, and the rule file says both.
    std::fs::remove_file(&last).expect("the third document goes");
    write(
        &successor,
        &text
            .replacen("\nstatus: current\n", "\nstatus: deprecated\n", 1)
            .replacen("  warrant: accepted\n", "  warrant: asserted\n", 1)
            .replacen("  accepted_by: fixture-acceptor\n", "", 1),
    );
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    for form in [RULE, CLAUDE_RULE, API_AGENTS] {
        let rule = read(&consumer.join(form));
        assert!(
            rule.contains(&format!("(`{SUCCESSOR}`, whose state is `deprecated`, which no person has accepted) replaced it.")),
            "{form}\n{rule}"
        );
    }
}

/// The answer of one MCP tool, as the line the server writes.
fn served(consumer: &Path, tool: &str, arguments: &str) -> String {
    use std::io::Write;
    use std::process::Stdio;
    let input = format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{{}}}}\n{{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":{{\"name\":\"{tool}\",\"arguments\":{arguments}}}}}\n"
    );
    let mut child = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(["mcp", "--now", "2026-12-26", "--root"])
        .arg(consumer)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("the binary runs");
    child
        .stdin
        .take()
        .expect("a stdin")
        .write_all(input.as_bytes())
        .expect("the requests write");
    let output = child.wait_with_output().expect("the server ends");
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .find(|line| line.contains("\"id\":2,"))
        .expect("the server answers the call")
        .to_string()
}

/// The query of #2775. The one document that answers it is the replaced
/// record, so leaving it out would leave no answer. `route` ranks it 1 of 1,
/// marks it and names the record in force, in text, in JSON and over MCP. So
/// do `explain` on the governed file and MCP `governing_docs_for_path`.
#[test]
fn a_why_query_that_only_a_replaced_record_answers_offers_it_marked_with_its_replacement() {
    let root = Root::scratch("why");
    let consumer = beacon(&root);
    let record = |file: &str, id: &str, status: &str, summary: &str, relations: &str| {
        write(
            &consumer.join("docs/decisions").join(file),
            &format!(
                "---\nid: {id}\ntitle: {id}\nstatus: {status}\nstatus_since: 2026-03-01\nlast_verified: 2026-08-20\nsummary: {summary}\nprovenance:\n  warrant: accepted\n  agency: human\n  accepted_by: fixture-acceptor\n  evidence_basis: unevidenced\nrelations:\n{relations}---\n\n# {id}\n\n## Context\n\nA fixture.\n\n## Decision\n\nA fixture.\n\n## Consequences\n\nA fixture.\n"
            ),
        );
    };
    let old = "docs/decisions/0001-postgres.md";
    let new = "docs/decisions/0002-object-storage.md";
    record(
        "0001-postgres.md",
        "SCR-DR-0001",
        "superseded",
        "Why we keep invoices in Postgres.",
        "  superseded_by:\n    - SCR-DR-0002\n  governs:\n    - src/api/**\n",
    );
    record(
        "0002-object-storage.md",
        "SCR-DR-0002",
        "current",
        "Blobs go to object storage.",
        "  supersedes:\n    - SCR-DR-0001\n  governs:\n    - src/api/**\n",
    );
    let mark = format!("[superseded: replaced by SCR-DR-0002, {new}]");
    let line = format!("{old} (SCR-DR-0001) — Why we keep invoices in Postgres. {mark}");
    let squeezed = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    let members = format!(
        "\"state\":\"superseded\",\"live\":false,\"replaced_by\":[{{\"path\":\"{new}\",\"id\":\"SCR-DR-0002\",\"live\":true}}]"
    );
    let compact = |text: &str| {
        text.lines()
            .map(str::trim)
            .collect::<String>()
            .replace("\": ", "\":")
    };

    let task = "why do we keep invoices in Postgres";
    let text = run(&consumer, &["route", task]);
    assert!(squeezed(&text.out).contains(&line), "{}", text.out);
    assert!(text.out.contains("rank 1 of 1"), "{}", text.out);
    let json = run(&consumer, &["route", task, "--json"]);
    assert!(compact(&json.out).contains(&members), "{}", json.out);
    let tool = served(&consumer, "route", &format!("{{\"task\":\"{task}\"}}"));
    assert!(tool.contains(&line), "{tool}");
    assert!(tool.contains(&members), "{tool}");

    let explained = run(&consumer, &["explain", "src/api/x.rs"]);
    assert!(
        squeezed(&explained.out).contains(&line),
        "{}",
        explained.out
    );
    let explained = run(&consumer, &["explain", "src/api/x.rs", "--json"]);
    let tool = served(
        &consumer,
        "governing_docs_for_path",
        "{\"path\":\"src/api/x.rs\"}",
    );
    let structured = tool
        .split_once("\"structuredContent\":")
        .and_then(|(_, rest)| rest.split_once(",\"_meta\":"))
        .map(|(object, _)| object)
        .expect("the answer carries structuredContent");
    assert!(structured.contains(&members), "{structured}");
    assert!(
        structured.contains("\"state\":\"current\",\"live\":true,\"replaced_by\":[]"),
        "a live document says so\n{structured}"
    );
    assert_eq!(
        compact(&explained.out),
        structured,
        "one value, two surfaces"
    );
    let resolved = served(&consumer, "resolve_identifier", "{\"id\":\"SCR-DR-0001\"}");
    assert!(resolved.contains(&line), "{resolved}");

    // The hook writes the line that the engine writes, from the members.
    let hook = hook_read(&consumer, "src/api/x.rs");
    assert!(hook.contains(&line), "{hook}");
    // A draft and a retired record with no replacement, by the same words.
    for (status, words) in [
        (
            "draft",
            "[draft: not live, and no replacement in force is named]",
        ),
        (
            "deprecated",
            "[deprecated: not live, and no replacement in force is named]",
        ),
    ] {
        record(
            "0001-postgres.md",
            "SCR-DR-0001",
            status,
            "Why we keep invoices in Postgres.",
            "  governs:\n    - src/api/**\n",
        );
        record(
            "0002-object-storage.md",
            "SCR-DR-0002",
            "current",
            "Blobs go to object storage.",
            "  governs:\n    - src/api/**\n",
        );
        for out in [
            hook_read(&consumer, "src/api/x.rs"),
            hook_read(&consumer, old),
            squeezed(&run(&consumer, &["explain", "src/api/x.rs"]).out),
        ] {
            assert!(out.contains(words), "{status}\n{out}");
        }
    }
}

/// A pattern may hold a `"`, because a path may. Inside the quoted `applyTo`
/// it is escaped, or the front matter does not load. The `source-tree`
/// resolver binds no pattern with a `\`, so the unit case in `agent_rules.rs`
/// holds that escape.
///
/// Unix alone: Windows refuses a `"` in a file name, so no path on Windows
/// holds one and the case cannot plant the file its pattern names.
#[cfg(unix)]
#[test]
fn an_apply_to_whose_pattern_holds_a_quote_loads_to_the_declared_pattern() {
    let root = Root::scratch("escape");
    let consumer = beacon(&root);
    let standard = consumer.join("docs/standards/api-design.md");
    std::fs::write(
        &standard,
        read(&standard).replacen(
            "  governs:\n    - src/api/**\n",
            "  governs:\n    - 'src/q\"uote/**'\n",
            1,
        ),
    )
    .expect("the standard is rewritten");
    write(&consumer.join("src/q\"uote/a.rs"), "fn a() {}\n");

    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let text = read(&consumer.join(RULE));
    let loaded = headwater_yaml::load(front_matter(&text))
        .unwrap_or_else(|errors| panic!("the front matter loads: {errors:?}\n{text}"))
        .value;
    let apply_to = loaded
        .as_map()
        .and_then(|members| members.get("applyTo"))
        .and_then(|node| node.value.as_scalar())
        .map(|scalar| scalar.text.clone())
        .unwrap_or_else(|| panic!("`applyTo` is a string\n{text}"));
    assert_eq!(apply_to, "src/q\"uote/**", "{text}");
}

/// The check rule that reports a rule file past its budget (#2090).
const BUDGET_RULE: &str = "projection.budget.exceeded";

/// The three rules of the prune cases, in derived reading precedence. The
/// standard `regulates` the delivery functional spec, which is the governance
/// family, so it precedes it. The technical spec `realizes` the functional
/// spec, `nucleus: to`, so the functional spec is its nucleus and precedes it.
///
/// The technical spec is renamed `build.md`, so that the order of the rule
/// paths is `api-design`, `build`, `functional`, which is not the reading
/// order. A prune by path order would then keep the satellite and drop its
/// nucleus, which is the defect the cases exist to catch.
const STANDARD: &str = ".github/instructions/api-design.instructions.md";
const NUCLEUS: &str = ".github/instructions/functional.instructions.md";
const SATELLITE: &str = ".github/instructions/build.instructions.md";

/// The source of [`SATELLITE`], renamed from `technical.md`.
const SATELLITE_SOURCE: &str = "docs/component-specs/delivery/build.md";

/// An `agent_rules` over every shelf with the two budget figures given.
fn every_shelf(per_file: u64, aggregate: u64) -> String {
    format!(
        "    - kind: agent_rules\n      output: \".github/instructions/{{name}}.instructions.md\"\n      budget: {{per_file: {per_file}, aggregate: {aggregate}}}\n"
    )
}

/// The Beacon corpus with `governs: src/api/**` on the standard, on the
/// delivery functional spec and on the delivery technical spec, and the
/// projection declared over every shelf with a budget that admits all three.
/// Generated once, and the byte size of each of the three rule files, in the
/// order [`STANDARD`], [`NUCLEUS`], [`SATELLITE`].
fn three_rules(root: &Root) -> (PathBuf, [u64; 3]) {
    let consumer = beacon_declaring(root, &every_shelf(1_000_000, 1_000_000));
    govern(&consumer.join("docs/component-specs/delivery/functional.md"));
    std::fs::rename(
        consumer.join("docs/component-specs/delivery/technical.md"),
        consumer.join(SATELLITE_SOURCE),
    )
    .expect("the technical spec is renamed");
    govern(&consumer.join(SATELLITE_SOURCE));
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let size = |path: &str| read(&consumer.join(path)).len() as u64;
    let sizes = [size(STANDARD), size(NUCLEUS), size(SATELLITE)];
    (consumer, sizes)
}

/// Declares the budget again and resolves, so that the next run reads it.
fn rebudget(consumer: &Path, per_file: u64, aggregate: u64) {
    let overlay = read(&consumer.join(".headwater/overlay.yml"));
    let rebudgeted: String = overlay
        .lines()
        .map(|line| match line.starts_with("      budget: ") {
            true => format!("      budget: {{per_file: {per_file}, aggregate: {aggregate}}}\n"),
            false => format!("{line}\n"),
        })
        .collect();
    assert_ne!(overlay, rebudgeted, "the overlay declares a budget");
    write(&consumer.join(".headwater/overlay.yml"), &rebudgeted);
    let resolved = run(consumer, &["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "{resolved:?}");
}

/// The findings of the budget rule in a `check` run, each with the lines the
/// report wrapped it over joined by one space. A finding opens on the rule
/// name, with or without the obligation it reaches, and ends at its `fix:`.
fn budget_findings(ran: &Ran) -> Vec<String> {
    let opens = [format!("{BUDGET_RULE}: "), format!("{BUDGET_RULE} (")];
    let mut found: Vec<String> = Vec::new();
    let mut open = false;
    for line in ran.out.lines() {
        let line = line.trim();
        if opens.iter().any(|open| line.starts_with(open.as_str())) && line.contains(':') {
            found.push(line.to_string());
            open = true;
        } else if open && !line.is_empty() && !line.starts_with("fix:") {
            let last = found.last_mut().expect("a finding is open");
            last.push(' ');
            last.push_str(line);
        } else {
            open = false;
        }
    }
    found
}

/// HW-DR-0115 measures the budget in bytes. A summary in multibyte text is
/// longer in bytes than in characters, so a `per_file` equal to the character
/// count of the rule withholds it.
#[test]
fn a_rule_whose_summary_is_multibyte_is_measured_in_bytes_not_characters() {
    let root = Root::scratch("multibyte");
    let consumer = beacon_declaring(&root, &every_shelf(1_000_000, 1_000_000));
    let standard = consumer.join("docs/standards/api-design.md");
    let edited = read(&standard).replace(
        "summary: The rules every Beacon component",
        "summary: The naïve façade rules, déjà vu über alles, every Beacon component",
    );
    assert_ne!(read(&standard), edited, "the summary is edited");
    write(&standard, &edited);
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let text = read(&consumer.join(RULE));
    assert!(
        text.contains("naïve façade"),
        "the rule carries the summary\n{text}"
    );
    let bytes = text.len() as u64;
    let chars = text.chars().count() as u64;
    assert!(
        chars < bytes,
        "the rule holds multibyte text: {chars} chars, {bytes} bytes"
    );
    rebudget(&consumer, chars, 1_000_000);

    let checked = run(&consumer, &["check"]);
    let found = budget_findings(&checked);
    assert_eq!(found.len(), 1, "one per-file finding\n{checked:?}");
    for named in [RULE.to_string(), format!("{bytes} bytes")] {
        assert!(
            found[0].contains(&named),
            "the per-file finding names `{named}`\n{checked:?}"
        );
    }

    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    assert!(!consumer.join(RULE).exists(), "{generated:?}");
}

/// HW-DR-0115: the prune drops from the satellite end of the derived reading
/// precedence. Two of three rules fit the aggregate. A prune by path order
/// would drop the standard, which sorts last, and a prune by size would drop
/// the largest. Only the precedence order drops the satellite and keeps its
/// nucleus.
#[test]
fn an_aggregate_two_rules_fit_prunes_the_satellite_and_check_reports_the_projection_once() {
    let root = Root::scratch("aggregate");
    let (consumer, [standard, nucleus, satellite]) = three_rules(&root);
    let aggregate = standard + nucleus;
    let total = standard + nucleus + satellite;
    rebudget(&consumer, aggregate, aggregate);

    let checked = run(&consumer, &["check"]);
    let found = budget_findings(&checked);
    assert_eq!(found.len(), 1, "exactly one aggregate finding\n{checked:?}");
    for named in [
        "`projections.".to_string(),
        "`agent_rules`".to_string(),
        format!("{total} bytes"),
        format!("`budget.aggregate` is {aggregate}"),
        "withholds 1 rule ".to_string(),
    ] {
        assert!(
            found[0].contains(&named),
            "the aggregate finding names `{named}`\n{checked:?}"
        );
    }

    // The satellite's rule that the larger budget wrote is still on disk, and
    // it carries the marker, so it would keep loading: the gate names it.
    let left = read(&consumer.join(SATELLITE));
    let stale = run(&consumer, &["generate", "--check"]);
    assert_eq!(stale.code, Some(1), "{stale:?}");
    let verdict = stale
        .out
        .lines()
        .skip_while(|line| !line.ends_with(SATELLITE))
        .nth(1)
        .unwrap_or_else(|| panic!("the gate names {SATELLITE}\n{stale:?}"));
    assert!(
        verdict.contains("another refusal withholds it"),
        "the gate holds the pruned rule as stale, and says `{verdict}`\n{stale:?}"
    );
    // The prune drops a rule and never its source: every source document
    // reads the same bytes after the run.
    let sources = [
        "docs/standards/api-design.md",
        "docs/component-specs/delivery/functional.md",
        SATELLITE_SOURCE,
    ];
    let before: Vec<String> = sources
        .iter()
        .map(|path| read(&consumer.join(path)))
        .collect();
    let pruned = run(&consumer, &["generate"]);
    assert_eq!(pruned.code, Some(0), "{pruned:?}");
    assert!(!consumer.join(SATELLITE).exists(), "{pruned:?}");
    let after: Vec<String> = sources
        .iter()
        .map(|path| read(&consumer.join(path)))
        .collect();
    assert_eq!(before, after, "the prune edited a source document");
    assert!(consumer.join(STANDARD).is_file(), "{pruned:?}");
    assert!(consumer.join(NUCLEUS).is_file(), "{pruned:?}");
    let clean = run(&consumer, &["generate", "--check"]);
    assert_eq!(clean.code, Some(0), "{clean:?}");

    // Over a tree that is otherwise current, the marked copy alone fails the
    // gate, and a write removes it again.
    write(&consumer.join(SATELLITE), &left);
    let held = run(&consumer, &["generate", "--check"]);
    assert_eq!(held.code, Some(1), "{held:?}");
    let removed = run(&consumer, &["generate"]);
    assert_eq!(removed.code, Some(0), "{removed:?}");
    assert!(!consumer.join(SATELLITE).exists(), "{removed:?}");

    // An unmarked file at the path is authored: the gate passes over it, and
    // a write leaves it as it is.
    let authored = "Hand-written instructions.\n";
    write(&consumer.join(SATELLITE), authored);
    let beside = run(&consumer, &["generate", "--check"]);
    assert_eq!(beside.code, Some(0), "{beside:?}");
    let kept = run(&consumer, &["generate"]);
    assert_eq!(kept.code, Some(0), "{kept:?}");
    assert_eq!(read(&consumer.join(SATELLITE)), authored, "{kept:?}");
    std::fs::remove_file(consumer.join(SATELLITE)).expect("the authored file is removed");

    // From an empty directory, the same two files and not the third.
    std::fs::remove_dir_all(consumer.join(".github/instructions")).expect("the rules are removed");
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    assert!(consumer.join(STANDARD).is_file(), "{generated:?}");
    assert!(consumer.join(NUCLEUS).is_file(), "{generated:?}");
    assert!(
        !consumer.join(SATELLITE).exists(),
        "the satellite's rule is pruned before its nucleus's\n{generated:?}"
    );
    assert!(
        generated.out.contains(SATELLITE) && generated.out.contains(&format!("{aggregate}")),
        "the plan names the pruned rule and the aggregate\n{generated:?}"
    );
    let current = run(&consumer, &["generate", "--check"]);
    assert_eq!(current.code, Some(0), "{current:?}");
}

/// Done-when 1: a rule file past `per_file` is withheld, and the finding names
/// the file, its size, the figure and the two layers that can trim it.
#[test]
fn a_rule_past_per_file_is_not_written_and_check_names_its_size_and_the_layer_to_trim() {
    let root = Root::scratch("per-file");
    let (consumer, sizes) = three_rules(&root);
    let [standard, nucleus, satellite] = sizes;
    let largest = sizes.into_iter().max().expect("three sizes");
    assert_eq!(
        sizes.iter().filter(|size| **size == largest).count(),
        1,
        "one rule is the largest, so one alone is past the figure: {sizes:?}"
    );
    let (over, source) = match largest {
        size if size == standard => (STANDARD, "docs/standards/api-design.md"),
        size if size == nucleus => (NUCLEUS, "docs/component-specs/delivery/functional.md"),
        size if size == satellite => (SATELLITE, SATELLITE_SOURCE),
        _ => unreachable!(),
    };
    let per_file = largest - 1;
    rebudget(&consumer, per_file, 1_000_000);

    let checked = run(&consumer, &["check"]);
    let found = budget_findings(&checked);
    assert_eq!(found.len(), 1, "exactly one per-file finding\n{checked:?}");
    for named in [
        over.to_string(),
        format!("{largest} bytes"),
        format!("{per_file}"),
        format!("the `summary` of `{source}`"),
        format!(".budget.per_file` is {per_file}"),
    ] {
        assert!(
            found[0].contains(&named),
            "the per-file finding names `{named}`\n{checked:?}"
        );
    }

    std::fs::remove_dir_all(consumer.join(".github/instructions")).expect("the rules are removed");
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    assert!(!consumer.join(over).exists(), "{generated:?}");
    for kept in [STANDARD, NUCLEUS, SATELLITE]
        .into_iter()
        .filter(|path| *path != over)
    {
        assert!(consumer.join(kept).is_file(), "{kept}\n{generated:?}");
    }
    let current = run(&consumer, &["generate", "--check"]);
    assert_eq!(current.code, Some(0), "{current:?}");

    // The aggregate reads the rules that the per-file figure did not
    // withhold: the other two fit it exactly, so no aggregate finding.
    rebudget(
        &consumer,
        per_file,
        standard + nucleus + satellite - largest,
    );
    let exact = run(&consumer, &["check"]);
    let found = budget_findings(&exact);
    assert_eq!(found.len(), 1, "the per-file finding alone\n{exact:?}");
    assert!(found[0].contains(over), "{found:?}");
}

/// The gate in its third direction: a budget every rule fits exactly gives no
/// finding and withholds nothing.
#[test]
fn a_budget_every_rule_fits_exactly_reports_nothing_and_writes_all_three() {
    let root = Root::scratch("fits");
    let (consumer, [standard, nucleus, satellite]) = three_rules(&root);
    let largest = standard.max(nucleus).max(satellite);
    rebudget(&consumer, largest, standard + nucleus + satellite);
    let checked = run(&consumer, &["check"]);
    assert!(budget_findings(&checked).is_empty(), "{checked:?}");
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let current = run(&consumer, &["generate", "--check"]);
    assert_eq!(current.code, Some(0), "{current:?}");
    for kept in [STANDARD, NUCLEUS, SATELLITE] {
        assert!(consumer.join(kept).is_file(), "{kept}");
    }
}

/// HW-DR-0115 keeps the longest head of the reading order that fits, and
/// admits nothing further down into the gap. Here the satellite is smaller
/// than its nucleus, and the aggregate fits the standard and the satellite but
/// not the standard and the nucleus. A prune that filled the gap would keep
/// the satellite's rule and drop its nucleus's, which is the case the issue
/// exists to prevent, so both go.
#[test]
fn a_satellite_that_would_fit_the_gap_its_pruned_nucleus_left_is_pruned_too() {
    let root = Root::scratch("gap");
    let (consumer, _) = three_rules(&root);
    let technical = consumer.join(SATELLITE_SOURCE);
    std::fs::write(
        &technical,
        read(&technical).replacen(
            "summary: How the Beacon delivery worker is built, and where its state lives.",
            "summary: How it is built.",
            1,
        ),
    )
    .expect("the summary is shortened");
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let size = |path: &str| read(&consumer.join(path)).len() as u64;
    let (standard, nucleus, satellite) = (size(STANDARD), size(NUCLEUS), size(SATELLITE));
    assert!(satellite < nucleus, "{satellite} < {nucleus}");
    rebudget(&consumer, standard + satellite, standard + satellite);

    let checked = run(&consumer, &["check"]);
    let found = budget_findings(&checked);
    assert_eq!(found.len(), 1, "{checked:?}");
    assert!(found[0].contains("withholds 2 rules "), "{found:?}");

    std::fs::remove_dir_all(consumer.join(".github/instructions")).expect("the rules are removed");
    let pruned = run(&consumer, &["generate"]);
    assert_eq!(pruned.code, Some(0), "{pruned:?}");
    assert!(consumer.join(STANDARD).is_file(), "{pruned:?}");
    assert!(!consumer.join(NUCLEUS).exists(), "{pruned:?}");
    assert!(
        !consumer.join(SATELLITE).exists(),
        "the satellite's rule fits the gap and its nucleus's rule is pruned\n{pruned:?}"
    );
}

/// A rule file outlives the declaration that wrote it, and nothing on disk
/// names its directory any more. `.github/instructions/` is outside the corpus
/// root, so the census reads the marked files there for the orphan rule
/// (#2091). An agent harness would keep loading the leftover, so `--check`
/// names it and a write refuses until it is deleted. An unmarked file beside
/// it is authored, and nothing names or touches it.
#[test]
fn a_rule_file_whose_declaration_is_removed_is_named_by_generate_check_and_generate_refuses_until_it_is_deleted(
) {
    let root = Root::scratch("orphan");
    let consumer = beacon(&root);
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    assert!(
        read(&consumer.join(RULE)).contains("headwater:generated"),
        "the rule file is marked"
    );
    let hand = ".github/instructions/hand.instructions.md";
    let authored = "---\napplyTo: \"src/**\"\n---\nWritten by a person.\n";
    write(&consumer.join(hand), authored);

    write(
        &consumer.join(".headwater/overlay.yml"),
        "add:\n  identifier_schemes.standard_id.namespace: SCR\n  identifier_schemes.functional_spec_id.namespace: SCR\n  identifier_schemes.technical_spec_id.namespace: SCR\n  identifier_schemes.decision_id.namespace: SCR\n",
    );
    let resolved = run(&consumer, &["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "{resolved:?}");

    let checked = run(&consumer, &["generate", "--check"]);
    assert_eq!(checked.code, Some(1), "{checked:?}");
    let lines: Vec<&str> = checked.out.lines().collect();
    assert!(
        lines.windows(3).any(
            |window| window[0] == "marked, and written by no declaration"
                && window[1].trim() == RULE
                && window[2].contains("no declaration writes this path")
        ),
        "`--check` names the leftover rule file as an orphan\n{checked:?}"
    );
    assert!(
        !checked.out.contains("hand.instructions.md"),
        "`--check` names no unmarked file\n{checked:?}"
    );

    let refused = run(&consumer, &["generate"]);
    assert_ne!(refused.code, Some(0), "{refused:?}");
    assert!(
        consumer.join(RULE).exists(),
        "a refused write leaves the leftover where it is\n{refused:?}"
    );

    std::fs::remove_file(consumer.join(RULE)).expect("the leftover is deleted");
    let written = run(&consumer, &["generate"]);
    assert_eq!(written.code, Some(0), "{written:?}");
    let clean = run(&consumer, &["generate", "--check"]);
    assert_eq!(clean.code, Some(0), "{clean:?}");
    assert_eq!(
        read(&consumer.join(hand)),
        authored,
        "the authored file keeps its bytes"
    );
}

/// A rule file that a declaration still names and declined on this run is
/// named with the reason it was declined, not with the remedy to delete it.
/// A second standard with the same file stem makes the path a collision
/// (HW-DR-0115), so the copy an earlier run wrote is what that run derived,
/// and an agent harness would keep loading it (#2091).
#[test]
fn a_rule_file_a_stem_collision_declines_is_named_with_the_reason_and_not_the_delete_remedy() {
    let root = Root::scratch("declined");
    let consumer = beacon(&root);
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    write(
        &consumer.join("docs/standards/v2/api-design.md"),
        &read(&consumer.join("docs/standards/api-design.md"))
            .replace("id: SCR-STD-api-design", "id: SCR-STD-api-design-v2"),
    );

    let checked = run(&consumer, &["generate", "--check"]);
    assert_eq!(checked.code, Some(1), "{checked:?}");
    let lines: Vec<&str> = checked.out.lines().collect();
    assert!(
        lines.windows(3).any(|window| {
            window[0] == "marked, and written by no declaration"
                && window[1].trim() == RULE
                && window[2].contains("produced nothing on this run")
                && window[2].contains("share one file stem")
        }),
        "`--check` names the rule file with the reason its declaration declined it\n{checked:?}"
    );
    let refused = run(&consumer, &["generate"]);
    assert_ne!(refused.code, Some(0), "{refused:?}");
    assert!(consumer.join(RULE).exists(), "{refused:?}");
}

/// The projection of the Claude Code cases: rule files under `.claude/rules/`
/// for the `standards` shelf (#2196).
const CLAUDE_PROJECTION: &str = "    - kind: agent_rules\n      for: [standards]\n      output: \".claude/rules/{name}.md\"\n      budget: {per_file: 600, aggregate: 8192}\n";

/// The Claude Code rule file the API design standard owns.
const CLAUDE_RULE: &str = ".claude/rules/api-design.md";

/// The overlay of [`beacon_declaring`] with `projections` in place of the one
/// it was declared with.
fn redeclare(consumer: &Path, projections: &str) {
    write(
        &consumer.join(".headwater/overlay.yml"),
        &format!(
            "add:\n  identifier_schemes.standard_id.namespace: SCR\n  identifier_schemes.functional_spec_id.namespace: SCR\n  identifier_schemes.technical_spec_id.namespace: SCR\n  identifier_schemes.decision_id.namespace: SCR\n{projections}"
        ),
    );
    let resolved = run(consumer, &["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "{resolved:?}");
}

/// The `paths` list of a Claude Code rule file, each item as YAML loads it.
/// Panics when `paths` is not a sequence of strings, because Claude Code then
/// reads no scope and loads the rule in every session.
fn claude_paths(text: &str) -> Vec<String> {
    let loaded = headwater_yaml::load(front_matter(text))
        .unwrap_or_else(|errors| panic!("the front matter loads: {errors:?}\n{text}"))
        .value;
    let members = loaded.as_map().expect("the front matter is a mapping");
    assert!(
        members.get("applyTo").is_none(),
        "a Claude Code rule has no `applyTo`, which Claude Code ignores\n{text}"
    );
    members
        .get("paths")
        .and_then(|node| node.value.as_seq())
        .unwrap_or_else(|| panic!("`paths` is a sequence\n{text}"))
        .iter()
        .map(|item| {
            item.value
                .as_scalar()
                .map(|scalar| scalar.text.clone())
                .unwrap_or_else(|| panic!("each item of `paths` is a string\n{text}"))
        })
        .collect()
}

/// The decisive case of #2196. Claude Code reads `paths` from a rule under
/// `.claude/rules/`, ignores `applyTo`, and loads a rule with no `paths` in
/// every session (HW-DR-0124). So the file at that path is held byte for byte:
/// a `paths` list of single-quoted patterns, the marker, and the same pointer
/// body as the Copilot form.
#[test]
fn a_standard_that_governs_src_api_writes_one_claude_rule_file_whose_paths_list_is_the_governs_patterns_byte_for_byte(
) {
    let root = Root::scratch("claude");
    let consumer = beacon_declaring(&root, CLAUDE_PROJECTION);

    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let text = read(&consumer.join(CLAUDE_RULE));
    let expected = format!(
        "---\npaths:\n  - 'src/api/**'\n{}\n---\n\n[SCR-STD-api-design](../../docs/standards/api-design.md) (`docs/standards/api-design.md`) governs these files. The rules every Beacon component that exposes an HTTP interface answers to.\n\nRead that document before you edit these files.\n",
        headwater_mark::marker_member("agent_rules")
    );
    assert_eq!(text, expected);
    assert_eq!(claude_paths(&text), vec!["src/api/**".to_string()]);
    assert!(
        !consumer.join(RULE).exists(),
        "no Copilot file is written when only the Claude Code form is declared"
    );

    let clean = run(&consumer, &["generate", "--check"]);
    assert_eq!(clean.code, Some(0), "{clean:?}");

    // The gate in its other directions: a hand edit of the rule, and an edit
    // of the source's summary, each make the file stale and name it.
    let rule = consumer.join(CLAUDE_RULE);
    std::fs::write(&rule, text.replace("'src/api/**'", "'src/**'"))
        .expect("the rule file is edited by hand");
    let tampered = run(&consumer, &["generate", "--check"]);
    assert_eq!(tampered.code, Some(1), "{tampered:?}");
    assert!(tampered.out.contains(CLAUDE_RULE), "{tampered:?}");
    let restored = run(&consumer, &["generate"]);
    assert_eq!(restored.code, Some(0), "{restored:?}");
    assert_eq!(read(&rule), expected);

    let standard = consumer.join("docs/standards/api-design.md");
    std::fs::write(
        &standard,
        read(&standard).replace(
            "summary: The rules every Beacon component",
            "summary: The rules each Beacon component",
        ),
    )
    .expect("the summary is edited");
    let stale = run(&consumer, &["generate", "--check"]);
    assert_eq!(stale.code, Some(1), "{stale:?}");
    assert!(stale.out.contains(CLAUDE_RULE), "{stale:?}");
}

/// A Claude Code rule past `per_file` is withheld as a Copilot rule is: the
/// measurement is of the Claude Code bytes, `check` names it, and `generate`
/// then `generate --check` agree.
#[test]
fn a_claude_rule_past_per_file_is_not_written_and_check_names_it() {
    let root = Root::scratch("claude-per-file");
    let consumer = beacon_declaring(&root, CLAUDE_PROJECTION);
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let size = read(&consumer.join(CLAUDE_RULE)).len() as u64;

    let per_file = size - 1;
    redeclare(
        &consumer,
        &format!(
            "add_to:\n  projections:\n    - kind: agent_rules\n      for: [standards]\n      output: \".claude/rules/{{name}}.md\"\n      budget: {{per_file: {per_file}, aggregate: 8192}}\n"
        ),
    );

    let checked = run(&consumer, &["check"]);
    let found = budget_findings(&checked);
    assert_eq!(found.len(), 1, "exactly one per-file finding\n{checked:?}");
    for named in [
        CLAUDE_RULE.to_string(),
        format!("{size} bytes"),
        format!(".budget.per_file` is {per_file}"),
    ] {
        assert!(
            found[0].contains(&named),
            "the per-file finding names `{named}`\n{checked:?}"
        );
    }

    let stale = run(&consumer, &["generate", "--check"]);
    assert_eq!(
        stale.code,
        Some(1),
        "the copy the earlier run wrote is stale\n{stale:?}"
    );
    let withheld = run(&consumer, &["generate"]);
    assert_eq!(withheld.code, Some(0), "{withheld:?}");
    assert!(!consumer.join(CLAUDE_RULE).exists(), "{withheld:?}");
    let current = run(&consumer, &["generate", "--check"]);
    assert_eq!(current.code, Some(0), "{current:?}");
}

/// The two forms declared side by side, each with its own budget, which is
/// the common case since #2111: each writes its own file at its own path, in
/// its own form, and `generate --check` is clean.
#[test]
fn a_copilot_and_a_claude_declaration_side_by_side_each_write_their_own_form() {
    let root = Root::scratch("both");
    let consumer = beacon_declaring(&root, &format!("{PROJECTION}{CLAUDE_PROJECTION}"));
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");

    let copilot = read(&consumer.join(RULE));
    assert!(copilot.contains("applyTo: \"src/api/**\"\n"), "{copilot}");
    assert!(!copilot.contains("paths:"), "{copilot}");
    let claude = read(&consumer.join(CLAUDE_RULE));
    assert_eq!(claude_paths(&claude), vec!["src/api/**".to_string()]);
    assert_eq!(
        copilot.split_once("\n---\n").map(|(_, body)| body),
        claude.split_once("\n---\n").map(|(_, body)| body),
        "both forms carry one pointer body"
    );

    let clean = run(&consumer, &["generate", "--check"]);
    assert_eq!(clean.code, Some(0), "{clean:?}");
}

/// `.claude/rules/` is outside the corpus root, as `.github/instructions/` is,
/// so a Claude Code rule whose declaration is removed is named by the orphan
/// rule (#2091), and an unmarked file a person wrote there is not.
#[test]
fn a_claude_rule_whose_declaration_is_removed_is_named_by_generate_check() {
    let root = Root::scratch("claude-orphan");
    let consumer = beacon_declaring(&root, CLAUDE_PROJECTION);
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let hand = ".claude/rules/hand.md";
    let authored = "---\npaths:\n  - 'src/**'\n---\nWritten by a person.\n";
    write(&consumer.join(hand), authored);

    redeclare(&consumer, "");

    let checked = run(&consumer, &["generate", "--check"]);
    assert_eq!(checked.code, Some(1), "{checked:?}");
    let lines: Vec<&str> = checked.out.lines().collect();
    assert!(
        lines.windows(3).any(
            |window| window[0] == "marked, and written by no declaration"
                && window[1].trim() == CLAUDE_RULE
                && window[2].contains("no declaration writes this path")
        ),
        "`--check` names the leftover Claude Code rule as an orphan\n{checked:?}"
    );
    assert!(
        !checked.out.contains("hand.md"),
        "`--check` names no unmarked file\n{checked:?}"
    );

    let refused = run(&consumer, &["generate"]);
    assert_ne!(refused.code, Some(0), "{refused:?}");
    assert!(consumer.join(CLAUDE_RULE).exists(), "{refused:?}");

    std::fs::remove_file(consumer.join(CLAUDE_RULE)).expect("the leftover is deleted");
    let written = run(&consumer, &["generate"]);
    assert_eq!(written.code, Some(0), "{written:?}");
    let clean = run(&consumer, &["generate", "--check"]);
    assert_eq!(clean.code, Some(0), "{clean:?}");
    assert_eq!(read(&consumer.join(hand)), authored);
}

/// Headwater anchors a pattern with no `/` at the root and reads `[` as a
/// literal, and Claude Code floats the first to every depth and reads the
/// second as a bracket expression (HW-DR-0124). So `Cargo.toml` is written
/// `/Cargo.toml`, `[` is escaped `\[`, and a `'` doubles inside its single
/// quotes, and each item loads back to that text.
#[test]
fn a_claude_rule_anchors_a_slashless_pattern_and_escapes_a_bracket_and_a_quote() {
    let root = Root::scratch("claude-translate");
    let consumer = beacon_declaring(&root, CLAUDE_PROJECTION);
    let standard = consumer.join("docs/standards/api-design.md");
    std::fs::write(
        &standard,
        read(&standard).replacen(
            "  governs:\n    - src/api/**\n",
            "  governs:\n    - Cargo.toml\n    - \"src/[v1]/**\"\n    - \"src/it's/**\"\n",
            1,
        ),
    )
    .expect("the standard is rewritten");
    write(&consumer.join("Cargo.toml"), "[package]\n");
    write(&consumer.join("src/[v1]/a.rs"), "fn a() {}\n");
    write(&consumer.join("src/it's/a.rs"), "fn a() {}\n");

    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let text = read(&consumer.join(CLAUDE_RULE));
    assert!(
        text.starts_with(
            "---\npaths:\n  - '/Cargo.toml'\n  - 'src/\\[v1]/**'\n  - 'src/it''s/**'\n\"headwater:generated\""
        ),
        "{text}"
    );
    assert_eq!(
        claude_paths(&text),
        vec![
            "/Cargo.toml".to_string(),
            "src/\\[v1]/**".to_string(),
            "src/it's/**".to_string(),
        ]
    );
    let clean = run(&consumer, &["generate", "--check"]);
    assert_eq!(clean.code, Some(0), "{clean:?}");
}

/// Claude Code expands `{a,b}` and documents no escape for a literal `{` or
/// `\`, so a source whose pattern holds one is withheld, with the pattern
/// named, rather than written as a rule that loads on files the source does
/// not govern. Its path is pruned, so a copy an earlier run wrote is stale.
#[test]
fn a_claude_rule_whose_pattern_holds_a_brace_is_withheld_and_names_the_pattern() {
    let root = Root::scratch("claude-brace");
    let consumer = beacon_declaring(&root, CLAUDE_PROJECTION);
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    assert!(consumer.join(CLAUDE_RULE).is_file());

    let standard = consumer.join("docs/standards/api-design.md");
    std::fs::write(
        &standard,
        read(&standard).replacen(
            "  governs:\n    - src/api/**\n",
            "  governs:\n    - src/api/**\n    - \"src/{a,b}/**\"\n",
            1,
        ),
    )
    .expect("the standard is rewritten");
    write(&consumer.join("src/{a,b}/c.rs"), "fn c() {}\n");

    let stale = run(&consumer, &["generate", "--check"]);
    assert_eq!(stale.code, Some(1), "{stale:?}");
    assert!(stale.out.contains(CLAUDE_RULE), "{stale:?}");

    let withheld = run(&consumer, &["generate"]);
    assert_eq!(withheld.code, Some(0), "{withheld:?}");
    assert!(
        !consumer.join(CLAUDE_RULE).exists(),
        "the copy the earlier run wrote is removed\n{withheld:?}"
    );
    let printed = format!("{}{}", withheld.out, withheld.err);
    for named in [CLAUDE_RULE, "src/{a,b}/**", "HW-DR-0124"] {
        assert!(
            printed.contains(named),
            "the refusal names `{named}`\n{withheld:?}"
        );
    }
    let current = run(&consumer, &["generate", "--check"]);
    assert_eq!(current.code, Some(0), "{current:?}");
}

/// Both forms over the `standards` shelf, with a budget no rule of these cases
/// reaches, so that a case reads where each file lands and not its fate.
const BOTH_FORMS: &str = "    - kind: agent_rules\n      for: [standards]\n      output: \".github/instructions/{name}.instructions.md\"\n      budget: {per_file: 4096, aggregate: 65536}\n    - kind: agent_rules\n      for: [standards]\n      output: \".claude/rules/{name}.md\"\n      budget: {per_file: 4096, aggregate: 65536}\n";

/// Makes `repo` the top level of a git work tree.
fn git_init(repo: &Path) {
    std::fs::create_dir_all(repo).expect("the repository directory is made");
    let output = Command::new("git")
        .args(["init", "-q"])
        .arg(repo)
        .output()
        .expect("git runs");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// The `applyTo` value of a Copilot rule file.
fn apply_to(text: &str) -> String {
    let loaded = headwater_yaml::load(front_matter(text))
        .unwrap_or_else(|errors| panic!("the front matter loads: {errors:?}\n{text}"))
        .value;
    loaded
        .as_map()
        .and_then(|members| members.get("applyTo"))
        .and_then(|node| node.value.as_scalar())
        .map(|scalar| scalar.text.clone())
        .unwrap_or_else(|| panic!("`applyTo` is a string\n{text}"))
}

/// The target of the one Markdown link in a rule body.
fn link_of(text: &str) -> String {
    let open = text.find("](").expect("the body holds a link") + 2;
    let close = open + text[open..].find(')').expect("the link closes");
    text[open..close].to_string()
}

/// The decisive case of #2238. A harness reads rule files from the top level
/// of the repository and evaluates each pattern from there, so a root at
/// `ctx/` writes each rule under `<rule dir>/ctx/` at the top level, with
/// every pattern and the source path prefixed `ctx/`.
#[test]
fn a_root_in_a_subfolder_writes_each_rule_where_its_harness_reads_it_and_its_patterns_match_from_the_repository_root(
) {
    let root = Root::scratch("subfolder");
    let repo = root.path().join("repo");
    git_init(&repo);
    let consumer = repo.join("ctx");
    assemble(&publish(&root), &consumer, BOTH_FORMS);

    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");

    let copilot = repo.join(".github/instructions/ctx/api-design.instructions.md");
    let text = read(&copilot);
    let applied = apply_to(&text);
    assert_eq!(applied, "ctx/src/api/**", "{text}");
    assert!(
        Pattern::new(&applied).matches("ctx/src/api/x.rs"),
        "`applyTo: {applied}` admits ctx/src/api/x.rs from the repository root\n{text}"
    );
    assert!(
        !Pattern::new(&applied).matches("src/api/x.rs"),
        "`applyTo: {applied}` admits no file outside the root\n{text}"
    );
    assert!(
        text.contains("(`ctx/docs/standards/api-design.md`)"),
        "the body names the source from the repository root\n{text}"
    );
    let link = link_of(&text);
    let target = copilot
        .parent()
        .expect("the rule has a directory")
        .join(&link);
    assert_eq!(
        target.canonicalize().ok(),
        consumer
            .join("docs/standards/api-design.md")
            .canonicalize()
            .ok(),
        "the link `{link}` resolves from the rule file to the source\n{text}"
    );

    let claude = read(&repo.join(".claude/rules/ctx/api-design.md"));
    assert_eq!(
        claude_paths(&claude),
        vec!["ctx/src/api/**".to_string()],
        "{claude}"
    );
    assert!(claude.contains("\n  - 'ctx/src/api/**'\n"), "{claude}");

    // A pattern for the consumers is read from the top of their repository, so
    // it never takes the folder of this root (HW-DR-0210).
    let source = consumer.join("docs/standards/api-design.md");
    let marked = read(&source).replacen(
        "src/api/**",
        "[\"src/api/**\", \"{consumer}/src/api/**\", \"{consumer}/**/*.java\"]",
        1,
    );
    write(&source, &marked);
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let text = read(&copilot);
    let mut applied: Vec<&str> = text
        .lines()
        .find_map(|line| line.strip_prefix("applyTo: "))
        .expect("the patterns")
        .trim_matches('"')
        .split(',')
        .collect();
    applied.sort_unstable();
    assert_eq!(applied, ["**/*.java", "ctx/src/api/**", "src/api/**"]);
    assert!(
        !generated.out.contains("does not state it"),
        "{generated:?}"
    );

    // As two entries and not one list, the two spellings are one edge. The
    // second declares none, so the report names the pattern that is lost.
    let twice = marked.replacen(
        "[\"src/api/**\", \"{consumer}/src/api/**\", \"{consumer}/**/*.java\"]",
        "src/api/**\n    - \"{consumer}/src/api/**\"",
        1,
    );
    assert_ne!(twice, marked);
    write(&source, &twice);
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    assert_eq!(apply_to(&read(&copilot)), "ctx/src/api/**");
    let said = generated
        .out
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        said.contains(
            "governs `{consumer}/src/api/**`, which repeats another target of it and adds no \
             edge, so `../.github/instructions/ctx/api-design.instructions.md` does not state it"
        ),
        "{said}"
    );
    write(&source, &marked);
    assert_eq!(run(&consumer, &["generate"]).code, Some(0));

    for unread in [".github", ".claude"] {
        assert!(
            !consumer.join(unread).exists(),
            "nothing is written under the root's own `{unread}`, which no harness reads\n{generated:?}"
        );
    }

    let clean = run(&consumer, &["generate", "--check"]);
    assert_eq!(clean.code, Some(0), "{clean:?}");

    let standard = consumer.join("docs/standards/api-design.md");
    std::fs::write(
        &standard,
        read(&standard).replace(
            "summary: The rules every Beacon component",
            "summary: The rules each Beacon component",
        ),
    )
    .expect("the summary is edited");
    let stale = run(&consumer, &["generate", "--check"]);
    assert_eq!(stale.code, Some(1), "{stale:?}");
    for named in [
        ".github/instructions/ctx/api-design.instructions.md",
        ".claude/rules/ctx/api-design.md",
    ] {
        assert!(
            stale.out.contains(named),
            "`--check` names `{named}`\n{stale:?}"
        );
    }
    let regenerated = run(&consumer, &["generate"]);
    assert_eq!(regenerated.code, Some(0), "{regenerated:?}");

    // The gate's third direction: an edit of the source's body, which the
    // pointer does not copy, leaves the files at the top level current.
    std::fs::write(
        &standard,
        format!("{}\nOne more line of the standard.\n", read(&standard)),
    )
    .expect("the body is edited");
    let unmoved = run(&consumer, &["generate", "--check"]);
    assert_eq!(unmoved.code, Some(0), "{unmoved:?}");

    // The budget reads the bytes the plan writes, prefix included: a
    // `per_file` one byte under the written file withholds it, and `check`
    // names the same byte count.
    let bytes = read(&copilot).len() as u64;
    rebudget(&consumer, bytes - 1, 65536);
    let checked = run(&consumer, &["check"]);
    let found: Vec<String> = budget_findings(&checked)
        .into_iter()
        .filter(|finding| finding.contains("ctx/api-design.instructions.md"))
        .collect();
    assert_eq!(found.len(), 1, "one per-file finding\n{checked:?}");
    assert!(
        found[0].contains(&format!("{bytes} bytes")),
        "`check` measures the {bytes} bytes `generate` wrote\n{checked:?}"
    );
    let withheld = run(&consumer, &["generate"]);
    assert_eq!(withheld.code, Some(0), "{withheld:?}");
    assert!(!copilot.exists(), "{withheld:?}");
    let agreed = run(&consumer, &["generate", "--check"]);
    assert_eq!(agreed.code, Some(0), "{agreed:?}");
}

/// Two roots in one repository write two files for one stem, one under each
/// root's own subdirectory, and neither root reads the other's file as an
/// orphan.
#[test]
fn two_roots_in_one_repository_write_distinct_rule_files_and_neither_reports_the_other_orphaned() {
    let root = Root::scratch("two-roots");
    let repo = root.path().join("repo");
    git_init(&repo);
    let published = publish(&root);
    for sub in ["a", "b"] {
        assemble(&published, &repo.join(sub), BOTH_FORMS);
        let generated = run(&repo.join(sub), &["generate"]);
        assert_eq!(generated.code, Some(0), "{generated:?}");
    }
    for sub in ["a", "b"] {
        let text = read(&repo.join(format!(
            ".github/instructions/{sub}/api-design.instructions.md"
        )));
        assert_eq!(apply_to(&text), format!("{sub}/src/api/**"), "{text}");
        let claude = read(&repo.join(format!(".claude/rules/{sub}/api-design.md")));
        assert_eq!(claude_paths(&claude), vec![format!("{sub}/src/api/**")]);
        let clean = run(&repo.join(sub), &["generate", "--check"]);
        assert_eq!(clean.code, Some(0), "{sub}: {clean:?}");
    }
}

/// A root at the top level of a work tree writes the bytes it writes with no
/// work tree at all, which are the bytes every case above this one holds. A
/// root in a subfolder beside it writes under `<rule dir>/ctx/`, and the top
/// root does not read those files as its orphans.
#[test]
fn a_root_at_the_top_level_writes_the_same_bytes_and_reads_a_nested_roots_rules_as_not_its_own() {
    let root = Root::scratch("top-level");
    let published = publish(&root);
    let alone = root.path().join("alone");
    assemble(&published, &alone, BOTH_FORMS);
    let generated = run(&alone, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");

    let repo = root.path().join("repo");
    git_init(&repo);
    assemble(&published, &repo, BOTH_FORMS);
    assemble(&published, &repo.join("ctx"), BOTH_FORMS);
    for at in [repo.join("ctx"), repo.clone()] {
        let generated = run(&at, &["generate"]);
        assert_eq!(generated.code, Some(0), "{generated:?}");
    }
    for rule in [RULE, CLAUDE_RULE] {
        assert_eq!(
            read(&repo.join(rule)),
            read(&alone.join(rule)),
            "a top-level root writes `{rule}` byte for byte as before"
        );
    }
    assert!(repo
        .join(".github/instructions/ctx/api-design.instructions.md")
        .is_file());
    assert!(repo.join(".claude/rules/ctx/api-design.md").is_file());
    for at in [repo.clone(), repo.join("ctx")] {
        let clean = run(&at, &["generate", "--check"]);
        assert_eq!(clean.code, Some(0), "{}: {clean:?}", at.display());
    }
}

/// A rule an earlier engine wrote under the subfolder root itself, where no
/// harness reads it, is an orphan under `--check` once the root writes at the
/// top level, so the upgrade leaves nothing behind.
#[test]
fn a_rule_an_earlier_engine_left_under_a_subfolder_root_is_orphaned_under_check() {
    let root = Root::scratch("leftover");
    let repo = root.path().join("repo");
    let consumer = repo.join("ctx");
    assemble(&publish(&root), &consumer, BOTH_FORMS);
    // No work tree yet, so the root reads as the top level and writes the
    // rule files under itself, as every engine before #2238 did.
    let earlier = run(&consumer, &["generate"]);
    assert_eq!(earlier.code, Some(0), "{earlier:?}");
    assert!(consumer.join(RULE).is_file());
    git_init(&repo);

    let checked = run(&consumer, &["generate", "--check"]);
    assert_eq!(checked.code, Some(1), "{checked:?}");
    for named in [RULE, CLAUDE_RULE] {
        assert!(
            checked.out.contains(named),
            "`--check` names the leftover `{named}`\n{checked:?}"
        );
    }
}

/// A root in a subfolder whose last `agent_rules` declaration is removed still
/// reads the rule files it wrote at the top level, so `--check` names each one
/// as an orphan, as #2091 holds for a root at the top level (HW-DR-0128).
#[test]
fn a_subfolder_roots_rule_files_are_orphaned_when_its_declaration_is_removed() {
    let root = Root::scratch("subfolder-removed");
    let repo = root.path().join("repo");
    git_init(&repo);
    let consumer = repo.join("ctx");
    assemble(&publish(&root), &consumer, BOTH_FORMS);
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");

    redeclare(&consumer, "");
    let checked = run(&consumer, &["generate", "--check"]);
    assert_eq!(checked.code, Some(1), "{checked:?}");
    for named in [
        ".github/instructions/ctx/api-design.instructions.md",
        ".claude/rules/ctx/api-design.md",
    ] {
        assert!(
            checked.out.contains(named),
            "`--check` names the orphan `{named}`\n{checked:?}"
        );
    }
}

/// A prefix of three directories walks up three times, so a walk capped at
/// one or two `../` fails. The rule files land under
/// `<rule dir>/a/b/c/` at the top level, the link walks back down through all three,
/// and the census reads every level, so the orphans are found after the
/// declaration goes.
#[test]
fn a_root_three_directories_down_writes_its_rules_under_all_three_and_finds_them_orphaned_after() {
    let root = Root::scratch("subfolder-deep");
    let repo = root.path().join("repo");
    git_init(&repo);
    let consumer = repo.join("a/b/c");
    assemble(&publish(&root), &consumer, BOTH_FORMS);
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");

    let copilot = repo.join(".github/instructions/a/b/c/api-design.instructions.md");
    let text = read(&copilot);
    assert_eq!(apply_to(&text), "a/b/c/src/api/**", "{text}");
    let link = link_of(&text);
    assert!(link.starts_with("../../../../../a/b/c/"), "{link}\n{text}");
    assert_eq!(
        copilot
            .parent()
            .expect("the rule has a directory")
            .join(&link)
            .canonicalize()
            .ok(),
        consumer
            .join("docs/standards/api-design.md")
            .canonicalize()
            .ok(),
        "the link `{link}` resolves from the rule file to the source\n{text}"
    );
    let claude = repo.join(".claude/rules/a/b/c/api-design.md");
    assert_eq!(
        claude_paths(&read(&claude)),
        vec!["a/b/c/src/api/**".to_string()]
    );
    assert!(!repo.join("a/.github").exists() && !repo.join("a/.claude").exists());
    let checked = run(&consumer, &["generate", "--check"]);
    assert_eq!(checked.code, Some(0), "{checked:?}");

    redeclare(&consumer, "");
    let orphaned = run(&consumer, &["generate", "--check"]);
    assert_eq!(orphaned.code, Some(1), "{orphaned:?}");
    for named in [
        ".github/instructions/a/b/c/api-design.instructions.md",
        ".claude/rules/a/b/c/api-design.md",
    ] {
        assert!(
            orphaned.out.contains(named),
            "`--check` names the orphan `{named}`\n{orphaned:?}"
        );
    }
}

/// A root in a subfolder whose corpus root is `.` reads a rule file an earlier
/// engine wrote under it as a census row. No declaration writes that path any
/// more, because the file moved to the top level, so `check` names it as a
/// marker nothing claims, without building the plan.
#[test]
fn a_leftover_rule_inside_a_subfolder_roots_corpus_is_a_marker_no_declaration_claims() {
    let root = Root::scratch("subfolder-unclaimed");
    let repo = root.path().join("repo");
    let consumer = repo.join("ctx");
    assemble(&publish(&root), &consumer, BOTH_FORMS);
    let declaration = consumer.join(".headwater/taxonomy.yml");
    write(
        &declaration,
        &read(&declaration).replace(
            "corpus:\n  root: docs\n",
            "corpus:\n  roots:\n    - docs\n    - .github\n",
        ),
    );
    let resolved = run(&consumer, &["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "{resolved:?}");
    let earlier = run(&consumer, &["generate"]);
    assert_eq!(earlier.code, Some(0), "{earlier:?}");
    assert!(consumer.join(RULE).is_file(), "{earlier:?}");

    // A finding opens on the rule name. The summary's `N instances of` line
    // names the rule as well, so it does not count.
    let unclaimed = |ran: &Ran| -> usize {
        ran.out
            .lines()
            .filter(|line| line.trim().starts_with("generated.marker.unclaimed"))
            .count()
    };
    let unmoved = run(&consumer, &["check"]);
    assert_eq!(
        unclaimed(&unmoved),
        0,
        "with no work tree the file is where the plan writes it\n{unmoved:?}"
    );
    git_init(&repo);
    let checked = run(&consumer, &["check"]);
    assert_eq!(
        unclaimed(&checked),
        1,
        "`check` names the leftover `{RULE}` as a marker no declaration claims\n{checked:?}"
    );
    assert!(checked.out.contains(RULE), "{checked:?}");
}

/// The Codex form (HW-DR-0140): one `AGENTS.md` in each directory that a
/// source of the `standards` shelf governs.
const AGENTS_PROJECTION: &str = "    - kind: agent_rules\n      for: [standards]\n      output: \"{dir}/AGENTS.md\"\n      budget: {per_file: 4096, aggregate: 16384}\n";

/// The per-directory file under the API code of the Beacon corpus.
const API_AGENTS: &str = "src/api/AGENTS.md";

/// A file at [`API_AGENTS`] that a person wrote: no marker.
const HAND_AGENTS: &str = "# API\n\nWritten by a person. Run the API tests before you commit.\n";

/// What the report says of a per-directory path that a hand-written file
/// holds (HW-DR-0140).
const YIELDED: &str = "never writes over one (HW-DR-0140)";

/// Adds `pattern` to the `governs` list of the API design standard, after the
/// `src/api/**` that [`govern`] wrote, with a file it matches so that it binds.
fn govern_also(consumer: &Path, pattern: &str, matched: &str) {
    let path = consumer.join("docs/standards/api-design.md");
    let text = read(&path);
    assert!(text.contains("    - src/api/**\n"), "{text}");
    let text = text.replacen(
        "    - src/api/**\n",
        &format!("    - src/api/**\n    - {pattern}\n"),
        1,
    );
    std::fs::write(&path, text).expect("the document is rewritten");
    write(&consumer.join(matched), "fn main() {}\n");
}

/// The report lines that name `path`, with the verdict line under each.
fn verdict_of(out: &str, path: &str) -> Vec<String> {
    let lines: Vec<&str> = out.lines().collect();
    lines
        .windows(2)
        .filter(|window| window[0].trim() == format!("agent_rules {path}"))
        .map(|window| window[1].trim().to_string())
        .collect()
}

/// The decisive case of #2197 (HW-DR-0140, the owner's "Skip and report"): a
/// hand-written `src/api/AGENTS.md` keeps every byte, the report names its
/// path as yielded and not as occupied, the second governed directory gets
/// its marked file, and neither `generate` nor `generate --check` fails.
#[test]
fn a_hand_written_agents_file_survives_generate_byte_for_byte_and_is_reported_as_yielded() {
    let root = Root::scratch("agents-yield");
    let consumer = beacon_declaring(&root, AGENTS_PROJECTION);
    govern_also(&consumer, "lib/**", "lib/y.rs");
    write(&consumer.join(API_AGENTS), HAND_AGENTS);

    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    assert_eq!(
        read(&consumer.join(API_AGENTS)),
        HAND_AGENTS,
        "the hand-written file keeps its bytes\n{generated:?}"
    );
    let lib = read(&consumer.join("lib/AGENTS.md"));
    assert!(lib.contains("headwater:generated"), "{lib}");
    assert!(
        lib.contains("(`docs/standards/api-design.md`) governs `lib/**`."),
        "the entry names the source and the patterns it maps here\n{lib}"
    );
    assert!(
        lib.contains("](../docs/standards/api-design.md)"),
        "the link is counted from the directory of the file\n{lib}"
    );
    let verdict = verdict_of(&generated.out, API_AGENTS);
    assert_eq!(verdict.len(), 1, "{generated:?}");
    assert!(verdict[0].contains(YIELDED), "{verdict:?}");
    assert!(!verdict[0].contains("will not overwrite it"), "{verdict:?}");

    let checked = run(&consumer, &["generate", "--check"]);
    assert_eq!(checked.code, Some(0), "{checked:?}");
    assert!(
        verdict_of(&checked.out, API_AGENTS)
            .first()
            .is_some_and(|line| line.contains(YIELDED)),
        "{checked:?}"
    );
    assert_eq!(read(&consumer.join(API_AGENTS)), HAND_AGENTS);
}

/// Two sources that govern one directory share its one file, in reading
/// precedence, and a `per_file` that holds the first entry alone drops the
/// second with a reason that names the figure (HW-DR-0140).
#[test]
fn two_sources_share_one_directory_file_and_per_file_drops_the_later_entry() {
    let root = Root::scratch("agents-share");
    let consumer = beacon_declaring(&root, AGENTS_PROJECTION);
    govern(&consumer.join("docs/standards/logging-baseline.md"));

    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let both = read(&consumer.join(API_AGENTS));
    let api = both
        .find("(`docs/standards/api-design.md`)")
        .unwrap_or_else(|| panic!("{both}"));
    let logging = both
        .find("(`docs/standards/logging-baseline.md`)")
        .unwrap_or_else(|| panic!("{both}"));
    assert!(api < logging, "precedence order, then path order\n{both}");
    assert_eq!(both.matches("headwater:generated").count(), 1, "{both}");

    // One byte short of both entries holds the first and not the second.
    let figure = both.len() - 1;
    write(
        &consumer.join(".headwater/overlay.yml"),
        &read(&consumer.join(".headwater/overlay.yml"))
            .replace("per_file: 4096", &format!("per_file: {figure}")),
    );
    let resolved = run(&consumer, &["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "{resolved:?}");
    let cut = run(&consumer, &["generate"]);
    assert_eq!(cut.code, Some(0), "{cut:?}");
    let first = read(&consumer.join(API_AGENTS));
    assert!(
        first.contains("(`docs/standards/api-design.md`)"),
        "{first}"
    );
    assert!(
        !first.contains("logging-baseline"),
        "the later entry is dropped\n{first}"
    );
    assert!(
        cut.out
            .contains(&format!("`budget.per_file`, which is {figure}")),
        "the drop names the figure\n{cut:?}"
    );
    let checked = run(&consumer, &["generate", "--check"]);
    assert_eq!(checked.code, Some(0), "{checked:?}");
}

/// A pattern whose directory is the root is withheld with the reason, and no
/// root `AGENTS.md` is written, because Codex reads one in every session
/// (HW-DR-0140). The patterns below the root still write.
#[test]
fn a_pattern_at_the_root_is_withheld_with_a_reason() {
    let root = Root::scratch("agents-top");
    let consumer = beacon_declaring(&root, AGENTS_PROJECTION);
    govern_also(&consumer, "Cargo.toml", "Cargo.toml");
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    assert!(
        !consumer.join("AGENTS.md").exists(),
        "no file at the root\n{generated:?}"
    );
    assert!(
        generated
            .out
            .contains("governs `Cargo.toml`, whose directory is the root"),
        "{generated:?}"
    );
    assert!(consumer.join(API_AGENTS).exists(), "{generated:?}");
}

/// `generate --check` holds a per-directory file: clean after `generate`, and
/// stale after an edit of the summary its entry carries.
#[test]
fn generate_check_holds_a_per_directory_file() {
    let root = Root::scratch("agents-check");
    let consumer = beacon_declaring(&root, AGENTS_PROJECTION);
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let clean = run(&consumer, &["generate", "--check"]);
    assert_eq!(clean.code, Some(0), "{clean:?}");

    let standard = consumer.join("docs/standards/api-design.md");
    std::fs::write(
        &standard,
        read(&standard).replacen(
            "summary: The rules every Beacon component",
            "summary: The edited rules every Beacon component",
            1,
        ),
    )
    .expect("the summary is edited");
    let stale = run(&consumer, &["generate", "--check"]);
    assert_eq!(stale.code, Some(1), "{stale:?}");
    assert!(
        verdict_of(&stale.out, API_AGENTS)
            .first()
            .is_some_and(|line| line.contains("not what this corpus")),
        "{stale:?}"
    );
}

/// A marked `AGENTS.md` that no declaration writes any more is named by
/// `generate --check` as an orphan, as a leftover rule file is (#2091,
/// HW-DR-0140). A hand-written one beside it is not named.
#[test]
fn a_per_directory_file_whose_declaration_is_removed_is_named_as_an_orphan() {
    let root = Root::scratch("agents-orphan");
    let consumer = beacon_declaring(&root, AGENTS_PROJECTION);
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    assert!(read(&consumer.join(API_AGENTS)).contains("headwater:generated"));
    write(&consumer.join("lib/AGENTS.md"), HAND_AGENTS);

    write(
        &consumer.join(".headwater/overlay.yml"),
        "add:\n  identifier_schemes.standard_id.namespace: SCR\n  identifier_schemes.functional_spec_id.namespace: SCR\n  identifier_schemes.technical_spec_id.namespace: SCR\n  identifier_schemes.decision_id.namespace: SCR\n",
    );
    let resolved = run(&consumer, &["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "{resolved:?}");

    let checked = run(&consumer, &["generate", "--check"]);
    assert_eq!(checked.code, Some(1), "{checked:?}");
    let lines: Vec<&str> = checked.out.lines().collect();
    assert!(
        lines.windows(3).any(
            |window| window[0] == "marked, and written by no declaration"
                && window[1].trim() == API_AGENTS
                && window[2].contains("no declaration writes this path")
        ),
        "`--check` names the leftover AGENTS.md as an orphan\n{checked:?}"
    );
    assert!(!checked.out.contains("lib/AGENTS.md"), "{checked:?}");
}

/// A symlink at the path is yielded and never followed: neither a link to a
/// marked file nor a dangling link is written through, and the target keeps
/// its bytes (HW-DR-0140).
#[cfg(unix)]
#[test]
fn a_symlinked_agents_file_is_yielded_and_not_followed() {
    let root = Root::scratch("agents-link");
    let consumer = beacon_declaring(&root, AGENTS_PROJECTION);
    govern_also(&consumer, "lib/**", "lib/y.rs");
    let target = consumer.join("elsewhere/marked.md");
    let marked = "---\n\"headwater:generated\": \"x\"\n---\n\nleft by hand\n";
    write(&target, marked);
    std::os::unix::fs::symlink(&target, consumer.join(API_AGENTS)).expect("linked");
    std::os::unix::fs::symlink(consumer.join("nowhere.md"), consumer.join("lib/AGENTS.md"))
        .expect("linked");

    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    assert_eq!(read(&target), marked, "the target keeps its bytes");
    for path in [API_AGENTS, "lib/AGENTS.md"] {
        let link = std::fs::symlink_metadata(consumer.join(path)).expect("the link is there");
        assert!(link.file_type().is_symlink(), "{path} is still a link");
        assert!(
            verdict_of(&generated.out, path)
                .first()
                .is_some_and(|line| line.contains(YIELDED)),
            "{path}\n{generated:?}"
        );
    }
    assert!(!consumer.join("nowhere.md").exists(), "{generated:?}");
    let checked = run(&consumer, &["generate", "--check"]);
    assert_eq!(checked.code, Some(0), "{checked:?}");
}

/// `{dir}` is admitted only as the whole template `{dir}/AGENTS.md`, so any
/// other template that holds it is refused with a reason that cites
/// HW-DR-0140, writes nothing and fails the run. `{dir}/{name}.md` does name
/// each source, and it fails too, because no source gets a file (#2500).
#[test]
fn a_dir_output_with_another_file_name_is_refused() {
    for (label, output, unwritten) in [
        ("agents-claude", "{dir}/CLAUDE.md", "src/api/CLAUDE.md"),
        ("agents-name", "{dir}/{name}.md", "src/api/api-design.md"),
    ] {
        let root = Root::scratch(label);
        let consumer = beacon_declaring(
            &root,
            &format!("    - kind: agent_rules\n      for: [standards]\n      output: \"{output}\"\n      budget: {{per_file: 4096, aggregate: 16384}}\n"),
        );
        let generated = fails_naming_the_declaration(&consumer, output);
        assert!(!consumer.join(unwritten).exists(), "{generated:?}");
        assert!(
            generated
                .out
                .contains("HW-DR-0140 admits it only as the whole"),
            "{generated:?}"
        );
    }
}

/// `aggregate` bounds every per-directory file together, and the prune drops
/// entries from the satellite end of the global order, so the later source
/// loses its entry while each file alone is under `per_file` (HW-DR-0140).
#[test]
fn aggregate_prunes_the_later_entry_across_directory_files() {
    let root = Root::scratch("agents-aggregate");
    let consumer = beacon_declaring(&root, AGENTS_PROJECTION);
    govern_also(&consumer, "lib/**", "lib/y.rs");
    govern(&consumer.join("docs/standards/logging-baseline.md"));
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let lib = read(&consumer.join("lib/AGENTS.md"));
    let api = read(&consumer.join(API_AGENTS));
    let logging = api
        .find("- [")
        .and_then(|first| {
            api[first + 1..]
                .find("\n- [")
                .map(|second| first + 1 + second + 1)
        })
        .unwrap_or_else(|| panic!("two entries\n{api}"));
    assert!(api[logging..].contains("logging-baseline"), "{api}");
    // Both files with the first source alone: the later entry does not fit.
    let figure = lib.len() + logging;
    write(
        &consumer.join(".headwater/overlay.yml"),
        &read(&consumer.join(".headwater/overlay.yml")).replace(
            "budget: {per_file: 4096, aggregate: 16384}",
            &format!("budget: {{per_file: {figure}, aggregate: {figure}}}"),
        ),
    );
    let resolved = run(&consumer, &["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "{resolved:?}");
    let pruned = run(&consumer, &["generate"]);
    assert_eq!(pruned.code, Some(0), "{pruned:?}");
    assert_eq!(read(&consumer.join("lib/AGENTS.md")), lib);
    assert_eq!(read(&consumer.join(API_AGENTS)), api[..logging].to_string());
    assert!(
        pruned
            .out
            .contains(&format!("`budget.aggregate` is {figure}")),
        "{pruned:?}"
    );
    let checked = run(&consumer, &["generate", "--check"]);
    assert_eq!(checked.code, Some(0), "{checked:?}");
}

/// A per-directory file that the budget empties is pruned, and a symlink at
/// its path is neither followed nor removed, even one to a marked file.
#[cfg(unix)]
#[test]
fn a_symlink_at_a_pruned_path_is_not_removed() {
    let root = Root::scratch("agents-pruned-link");
    let consumer = beacon_declaring(
        &root,
        "    - kind: agent_rules\n      for: [standards]\n      output: \"{dir}/AGENTS.md\"\n      budget: {per_file: 10, aggregate: 10}\n",
    );
    let target = consumer.join("elsewhere/marked.md");
    let marked = "---\n\"headwater:generated\": \"x\"\n---\n\nleft by hand\n";
    write(&target, marked);
    std::os::unix::fs::symlink(&target, consumer.join(API_AGENTS)).expect("linked");
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let link = std::fs::symlink_metadata(consumer.join(API_AGENTS)).expect("the link is there");
    assert!(link.file_type().is_symlink(), "{generated:?}");
    assert_eq!(read(&target), marked);
    let checked = run(&consumer, &["generate", "--check"]);
    assert_eq!(checked.code, Some(0), "{checked:?}");
}

/// A marked file at a withheld path that has one byte that is not UTF-8 shows
/// no marker, so the engine cannot tell who wrote it. Both directions of the
/// verb leave it and do not report it (#2720). The same file without the byte
/// is the control: `--check` names it and a write removes it.
#[test]
fn a_file_at_a_pruned_path_that_shows_no_marker_is_left_and_not_reported() {
    const WITHHOLDS: &str = "another refusal withholds it";
    let root = Root::scratch("agents-pruned-unreadable");
    let consumer = beacon_declaring(
        &root,
        "    - kind: agent_rules\n      for: [standards]\n      output: \"{dir}/AGENTS.md\"\n      budget: {per_file: 10, aggregate: 10}\n",
    );
    let at = consumer.join(API_AGENTS);
    let marked = "---\n\"headwater:generated\": \"x\"\n---\n\nan earlier run wrote this\n";
    let mut bytes = marked.as_bytes().to_vec();
    bytes.extend_from_slice(b"\xff\n");
    std::fs::create_dir_all(at.parent().expect("a directory")).expect("the directory is made");
    std::fs::write(&at, &bytes).expect("the bytes are written");
    for arguments in [&["generate"][..], &["generate", "--check"][..]] {
        let ran = run(&consumer, arguments);
        assert_eq!(ran.code, Some(0), "{arguments:?}: {ran:?}");
        assert!(!ran.out.contains(WITHHOLDS), "{arguments:?}: {ran:?}");
        assert_eq!(std::fs::read(&at).expect("the file is there"), bytes);
    }

    write(&at, marked);
    let checked = run(&consumer, &["generate", "--check"]);
    assert_eq!(checked.code, Some(1), "{checked:?}");
    assert!(checked.out.contains(WITHHOLDS), "{checked:?}");
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    assert!(!at.exists(), "{generated:?}");
}

/// Three sources govern one directory, in the reading order standard, nucleus,
/// satellite. A `per_file` that holds the standard and the satellite but not
/// the nucleus keeps the standard alone: the smaller satellite is not
/// admitted into the gap the nucleus left (HW-DR-0140, as HW-DR-0115). The
/// check rule names the file with the bytes it would hold with the nucleus.
#[test]
fn per_file_never_admits_a_satellite_entry_into_the_gap_its_nucleus_left() {
    let root = Root::scratch("agents-gap");
    let every = "    - kind: agent_rules\n      output: \"{dir}/AGENTS.md\"\n      budget: {per_file: 1000000, aggregate: 1000000}\n";
    let consumer = beacon_declaring(&root, every);
    govern(&consumer.join("docs/component-specs/delivery/functional.md"));
    std::fs::rename(
        consumer.join("docs/component-specs/delivery/technical.md"),
        consumer.join(SATELLITE_SOURCE),
    )
    .expect("the technical spec is renamed");
    govern(&consumer.join(SATELLITE_SOURCE));
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let all = read(&consumer.join(API_AGENTS));
    let entries: Vec<String> = all
        .split_inclusive('\n')
        .filter(|line| line.starts_with("- ["))
        .map(str::to_string)
        .collect();
    assert_eq!(entries.len(), 3, "{all}");
    assert!(entries[0].contains("api-design.md"), "{all}");
    assert!(entries[1].contains("delivery/functional.md"), "{all}");
    assert!(entries[2].contains(SATELLITE_SOURCE), "{all}");
    let head = all.find("- [").expect("an entry");
    assert!(
        entries[1].len() > entries[2].len(),
        "the case needs a nucleus entry longer than the satellite entry\n{all}"
    );
    let figure = head + entries[0].len() + entries[2].len();
    rebudget(&consumer, figure as u64, figure as u64);
    let cut = run(&consumer, &["generate"]);
    assert_eq!(cut.code, Some(0), "{cut:?}");
    assert_eq!(
        read(&consumer.join(API_AGENTS)),
        format!("{}{}", &all[..head], entries[0]),
        "the standard alone\n{cut:?}"
    );

    let checked = run(&consumer, &["check"]);
    let flat = checked.out.split_whitespace().collect::<Vec<_>>().join(" ");
    let would = head + entries[0].len() + entries[1].len();
    assert!(
        flat.contains(&format!("`{API_AGENTS}` is {would} bytes")),
        "`{BUDGET_RULE}` names the file and the bytes with the nucleus\n{checked:?}"
    );
}

/// The filter that the cases of #2989 add to an entry.
const LIVE: &str = "      filter: {include: {status: [current]}}\n";

/// The three forms of a rule file, each with `more` at its end.
fn three_forms(more: &str) -> String {
    [PROJECTION, CLAUDE_PROJECTION, AGENTS_PROJECTION]
        .map(|entry| format!("{entry}{more}"))
        .concat()
        .replace("per_file: 600", "per_file: 4096")
}

/// Asserts that `--check` holds each of `gone` as stale, that one write
/// removes each and no more than it has to, and that the gate is then clean.
fn goes_stale_then_goes(consumer: &Path, gone: &[&str]) {
    let stale = run(consumer, &["generate", "--check"]);
    assert_eq!(stale.code, Some(1), "{stale:?}");
    for path in gone {
        let verdicts = verdict_of(&stale.out, path);
        assert!(
            verdicts
                .first()
                .is_some_and(|verdict| verdict.contains("another refusal withholds it")),
            "{path}: {verdicts:?}\n{stale:?}"
        );
        assert!(consumer.join(path).is_file(), "the gate removes nothing");
    }
    let generated = run(consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    for path in gone {
        assert!(!consumer.join(path).exists(), "{path}\n{generated:?}");
    }
    let clean = run(consumer, &["generate", "--check"]);
    assert_eq!(clean.code, Some(0), "{clean:?}");
    assert!(!clean.out.contains("withholds it"), "{clean:?}");
}

/// A source that a status flip moves out of the filter loses its rule in each
/// of the three forms (#2989). `src/api/AGENTS.md` keeps the entry of the
/// other source, so it is rewritten, and `src/db/AGENTS.md` keeps none, so it
/// is removed.
#[test]
fn a_status_flip_out_of_the_filter_makes_the_rule_stale_in_each_form_and_a_write_removes_it() {
    let root = Root::scratch("filter-flip");
    let consumer = beacon_declaring(&root, &three_forms(LIVE));
    govern_also(&consumer, "src/db/**", "src/db/y.rs");
    govern(&consumer.join("docs/standards/logging-baseline.md"));
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let gone = [RULE, CLAUDE_RULE, "src/db/AGENTS.md"];
    for path in gone {
        assert!(consumer.join(path).is_file(), "{path}\n{generated:?}");
    }
    assert!(read(&consumer.join(API_AGENTS)).contains("docs/standards/api-design.md"));

    restate(&consumer, "deprecated");
    goes_stale_then_goes(&consumer, &gone);
    let shared = read(&consumer.join(API_AGENTS));
    assert!(!shared.contains("api-design.md"), "{shared}");
    assert!(shared.contains("logging-baseline.md"), "{shared}");
    assert!(consumer.join(".claude/rules/logging-baseline.md").is_file());

    // A file that a person wrote at a withheld path is left alone.
    write(&consumer.join("src/db/AGENTS.md"), HAND_AGENTS);
    for arguments in [&["generate"][..], &["generate", "--check"][..]] {
        let ran = run(&consumer, arguments);
        assert_eq!(ran.code, Some(0), "{arguments:?}: {ran:?}");
        assert_eq!(read(&consumer.join("src/db/AGENTS.md")), HAND_AGENTS);
    }
}

/// A rule file inside the corpus root is a row of the census, and the census
/// reads a marked row that nothing writes as an orphan, which refuses the run.
/// A path that an `agent_rules` withholds is none, so a write removes it there
/// too, for a filter that a later declaration adds and for a smaller budget.
#[test]
fn a_withheld_rule_inside_the_corpus_root_is_removed_and_refuses_no_run() {
    let root = Root::scratch("filter-inside");
    let inside = "    - kind: agent_rules\n      for: [standards]\n      output: \"docs/rules/{name}.md\"\n      budget: {per_file: 4096, aggregate: 16384}\n";
    let declared = |more: &str| {
        format!("add_to:\n  projections:\n{inside}{AGENTS_PROJECTION}").replace(
            "aggregate: 16384}\n",
            &format!("aggregate: 16384}}\n{more}"),
        )
    };
    let consumer = beacon_declaring(&root, &format!("{inside}{AGENTS_PROJECTION}"));
    govern_also(&consumer, "docs/component-specs/**", "src/db/y.rs");
    restate(&consumer, "deprecated");
    let gone = ["docs/rules/api-design.md", "docs/component-specs/AGENTS.md"];
    let fill = || {
        redeclare(&consumer, &declared(""));
        let generated = run(&consumer, &["generate"]);
        assert_eq!(generated.code, Some(0), "{generated:?}");
        for path in gone {
            assert!(consumer.join(path).is_file(), "{path}\n{generated:?}");
        }
    };
    fill();
    redeclare(&consumer, &declared(LIVE));
    goes_stale_then_goes(&consumer, &gone);

    fill();
    redeclare(
        &consumer,
        &declared("").replace(
            "per_file: 4096, aggregate: 16384",
            "per_file: 10, aggregate: 10",
        ),
    );
    goes_stale_then_goes(&consumer, &gone);
}

/// The check rule of the budget reads the rules that the filter admits, and
/// no more: an aggregate of their size gives no finding, and the same one with
/// no filter does.
#[test]
fn a_rule_the_filter_withholds_raises_no_budget_finding() {
    let root = Root::scratch("filter-budget");
    let consumer = beacon_declaring(&root, &format!("{PROJECTION}{LIVE}"));
    govern(&consumer.join("docs/standards/logging-baseline.md"));
    restate(&consumer, "deprecated");
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    assert!(!consumer.join(RULE).exists(), "{generated:?}");
    let size = read(&consumer.join(".github/instructions/logging-baseline.instructions.md")).len();
    let figure = format!("per_file: {size}, aggregate: {size}");
    let exact = PROJECTION.replace("per_file: 600, aggregate: 8192", &figure);
    redeclare(
        &consumer,
        &format!("add_to:\n  projections:\n{exact}{LIVE}"),
    );
    assert!(budget_findings(&run(&consumer, &["check"])).is_empty());
    let again = run(&consumer, &["generate"]);
    assert_eq!(again.code, Some(0), "{again:?}");
    let clean = run(&consumer, &["generate", "--check"]);
    assert_eq!(clean.code, Some(0), "{clean:?}");
    redeclare(&consumer, &format!("add_to:\n  projections:\n{exact}"));
    assert!(!budget_findings(&run(&consumer, &["check"])).is_empty());
}

/// A root in a subfolder writes its rules at the top level of the repository,
/// under its prefix, and the path of a withheld source moves the same way. A
/// path with no prefix would leave the stale rule where the harness loads it,
/// and would name the file of the root at the top level.
#[test]
fn a_rule_a_subfolder_root_withholds_is_removed_at_the_top_level() {
    let root = Root::scratch("filter-subfolder");
    let repo = root.path().join("repo");
    git_init(&repo);
    let published = publish(&root);
    let ctx = repo.join("ctx");
    assemble(
        &published,
        &ctx,
        &format!("{PROJECTION}{LIVE}").replace("per_file: 600", "per_file: 4096"),
    );
    let generated = run(&ctx, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let moved = "../.github/instructions/ctx/api-design.instructions.md";
    assert!(ctx.join(moved).is_file(), "{generated:?}");
    restate(&ctx, "deprecated");
    goes_stale_then_goes(&ctx, &[moved]);
}
