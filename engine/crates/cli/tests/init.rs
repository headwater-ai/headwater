// SPDX-License-Identifier: Apache-2.0
//! What `headwater init` writes, byte for byte.
//!
//! # The defect this file exists for
//!
//! `headwater init` writes two files, and until this file no test of this
//! workspace read one byte of either. One `match` arm of the verb emits two
//! messages under one condition: the comment it writes above `version: 0.0.0`,
//! and the line it prints in its report. #276 found those two drifted apart —
//! the printed one naming two routes and the written one naming a route an
//! adopter cannot take — because the printed one was held and the written one
//! was held by nothing. That arm is still one arm.
//!
//! `.claude/tutorial/drive.py` does hold part of it: three substrings of the
//! declaration, the literal `  version: 0.0.0` line, and the fact that the
//! overlay ends `add: {}`. That guard is real and it sits in the wrong place
//! twice over. It is six claims rather than the file, and its failure message
//! is about a sixteen-step tutorial rather than about `init`. Its own comment
//! named #174 as the missing test's home, and #174 is closed.
//!
//! This file is a characterization of the verb rather than a statement of
//! what the verb should write. It passed on the day it was written, against an
//! unmodified `init`. Its value is that the bytes now have a reader.
//!
//! # Why the two arms are asserted differently
//!
//! The blank-tree arm is asserted as bytes, because every byte of it is a
//! literal in the verb.
//!
//! The package-present arm embeds the version the package declares, so this
//! target reads that version out of the manifest it copied rather than writing
//! it here. A literal would be the defect #427 already caused once: a bump to
//! 4.0.0 moved six mentions in the tutorial, left one behind, and failed every
//! step from 5 to 16 of a tutorial that was right.
//!
//! # What the last line is for
//!
//! `add: {}` is the last line of the overlay, and `.claude/tutorial/drive.py`
//! splices the reader's edit in at exactly that offset. Holding it here makes
//! a break point at `init`, which is where it belongs.
//!
//! # One oddity this file pins rather than repairs
//!
//! The declaration carries one comment at column zero — `# A bundle is an
//! optional part of the package` — where every comment around it carries two
//! spaces. A `\` line continuation in the verb's format string eats the
//! leading whitespace of the line that follows it. YAML reads a comment
//! wherever it sits, so nothing downstream is wrong, and the adopter commits
//! the file all the same. It is pinned here rather than repaired, because this
//! target exists to record what the verb writes today.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The repository this test tree sits in.
fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// Everything the declaration carries before the version block.
const DECLARATION_HEAD: &str = r"# The consumer declaration, written by `headwater init`. It says two things,
# and they are different questions: what schema this repository takes, and what
# tree it walks.
#
# `headwater taxonomy resolve` reads this and writes .headwater/taxonomy.lock. Everything after that
# reads the lock and never these sources.

taxonomy:
  package: headwater/standard
";

/// The version block of the arm that found no package, which is an interview
/// stub, nine lines of comment and one commented field.
///
/// This constant is a copy of a string in the verb, and a copy checked against
/// nothing but itself is what #641 cost. The last case in this file runs the
/// route these bytes name, so the bytes have a reader that is not another copy
/// of them.
const NO_PACKAGE_VERSION: &str = r"  # INTERVIEW: no package of this name is under `.headwater/packages/` yet.
  # `headwater taxonomy vendor <dir-or-location> --expect <digest>` installs a
  # published artifact, unpacked or at the `https://` location of its zip. It
  # writes the digest on the line below and the version over 0.0.0. A package
  # directory copied into `.headwater/packages/` by hand writes neither: set
  # `version` to the version that package declares.
  # digest: sha256:<the digest the publisher printed>
  version: 0.0.0
";

/// Everything the declaration carries after the version block.
///
/// Its first line is the comment at column zero that the module header names.
const DECLARATION_TAIL: &str = r"# A bundle is an optional part of the package, and a selection is add-only.
  # INTERVIEW: which traditions does this corpus already follow?
  bundles: []
  overlay: .headwater/overlay.yml

";

/// The engine range the declaration asks for, between the `taxonomy:` block
/// and the `corpus:` block (#1600).
///
/// The value is the caret range of the engine that ran `init`, so it is built
/// from the engine version constant rather than written here: a literal would fail
/// this file on the next release for a reason that is not a defect.
fn engine_line() -> String {
    let (major, minor, _) =
        headwater_resolve::release::Version::read(headwater_resolve::release::ENGINE)
            .expect("this engine has a version")
            .core();
    let range = if major == 0 {
        format!(">=0.{minor} <0.{}", minor + 1)
    } else {
        format!(">={major}.{minor} <{}", major + 1)
    };
    format!(
        "# The engine this corpus asks for, in the range syntax of `requires_engine`.\n\
         # A check by an engine outside it says so, and `check --strict` fails.\n\
         engine: \"{range}\"\n\n"
    )
}

/// The `corpus:` block, the last thing the declaration carries.
const DECLARATION_CORPUS: &str = r"corpus:
  # Written by `headwater init`. Edit it here to move the corpus root.
  root: docs
  # The prefix of this corpus's own document numbers, as in ACME-DR-0001. Every
  # identifier scheme that states no namespace of its own takes it.
  # namespace: ACME
  # An exclusion states a reason. A pattern with none is a silent pass with a
  # configuration file in front of it, so the reason is not optional.
  # exclude:
  #   - path: docs/vendor/**
  #     reason: vendored copies of documents another team owns
";

/// The whole overlay. It is one arm, because `init` writes the same overlay
/// whether a package is on the tree or not.
const OVERLAY: &str = r#"# The adopter overlay, written by `headwater init`. It is an overlay and never a
# resolved taxonomy, so nothing here can weaken the package it sits on: a
# bundle selection is add-only, and an add-only overlay carries no operation
# that removes a base rule.
#
# Every block below is a question this engine cannot answer from a tree. It is
# prose about what this corpus is for, and a corpus does not state it.
#
# INTERVIEW 1 --- what does each purpose answer?
#
# A task is matched against declared purposes before it is matched against any
# text, and it is matched on the `answers` phrases first. Two purposes whose
# phrases share every term separate nothing, and every task then matches both
# equally. Read `headwater/standard`'s purposes, and add the phrases a person here would
# actually type.
#
#   add:
#     purposes.rationale.answers: ["why is it this way", "what was rejected"]
#
# INTERVIEW 2 --- what identifies a document, and what does the prefix mean?
#
# A relation names its target by identifier. A corpus whose documents carry none
# has no edges, and no check about an edge can say anything about it.
#
# A package leaves each scheme's namespace to the corpus, and the `namespace`
# line under `corpus:` in `.headwater/taxonomy.yml` answers it once: every
# scheme that states none takes it, in `headwater/standard` and in any bundle
# selected later. A scheme can still state its own at
# `identifier_schemes.<scheme>.namespace`. `headwater/standard` gives `decision`
# the scheme `decision_id`, so the kind below is an `override`, because `add`
# over a value the package already states is refused.
#
#   add:
#     identifier_schemes.doc_id: {pattern: "{namespace}-DOC-{slug}", allocation: minted-once}
#   override:
#     kinds.decision.identifier: {scheme: doc_id}
#
# INTERVIEW 3 --- what does this corpus already write?
#
# Run `headwater infer` once this file resolves. It reports the files that
# classify as nothing, which is the half a payload cannot carry, and the
# documents that state no summary, which nothing will route to.

add: {}
"#;

/// A scratch repository, and what one run of `init` leaves in it.
///
/// Dropping it removes the tree and every directory [`Root::beside`] made, so
/// a case that fails an assertion leaves nothing under the temporary directory
/// (#1158).
struct Root {
    at: PathBuf,
    beside: std::cell::RefCell<Vec<PathBuf>>,
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
        for at in self.beside.borrow().iter() {
            let _ = std::fs::remove_dir_all(at);
        }
    }
}

impl Root {
    /// A tree holding one Markdown file under `docs/`, which is the least that
    /// reaches the write path: `corpus_root::propose` proposes a corpus root
    /// from the directories that hold Markdown, and a tree with none is refused.
    ///
    /// `label` names the case rather than the process, for the reason
    /// `wiring.rs` records beside its own helper. Cargo runs the cases of one
    /// target as threads of one process, so a directory keyed on the process
    /// alone is a directory one case removes while another is reading it.
    fn over(label: &str) -> Root {
        let at =
            std::env::temp_dir().join(format!("headwater-cli-init-{}-{label}", std::process::id()));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(at.join("docs")).expect("the corpus directory is there");
        std::fs::write(at.join("docs/one.md"), "# a document\n").expect("the document writes");
        Root {
            at,
            beside: std::cell::RefCell::default(),
        }
    }

    /// The same tree, plus the manifest of the package this repository
    /// maintains.
    ///
    /// The manifest alone is the whole of the package-present arm, because
    /// `find_version` reads `package.yml` and opens nothing else. Copying the
    /// real one rather than writing a stand-in is what couples this file to
    /// the version the repository actually ships.
    fn with_package(label: &str) -> Root {
        let root = Root::over(label);
        let directory = root.at.join(".headwater/packages/headwater-standard");
        std::fs::create_dir_all(&directory).expect("the package directory is there");
        std::fs::copy(
            repository().join(".headwater/packages/headwater-standard/package.yml"),
            directory.join("package.yml"),
        )
        .expect("the manifest copies");
        root
    }

    /// One run of the verb over this root.
    ///
    /// The exit status is asserted here rather than returned, because every
    /// case below reads a file the verb writes and a refusal writes neither.
    fn init(&self) {
        let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
            .args(["init", "--root"])
            .arg(&self.at)
            .output()
            .expect("the binary runs");
        assert_eq!(
            output.status.code(),
            Some(0),
            "`headwater init` writes both files:\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    fn read(&self, relative: &str) -> String {
        std::fs::read_to_string(self.at.join(relative)).expect("the written file reads")
    }

    /// The version the copied manifest declares, read rather than written.
    ///
    /// The assertion on the count is the point of the helper. A manifest that
    /// stops declaring a version at the top level, or that declares two, fails
    /// here and names what it found, rather than silently answering with the
    /// wrong line.
    fn declared_version(&self) -> String {
        declared_version_at(
            &self
                .at
                .join(".headwater/packages/headwater-standard/package.yml"),
        )
    }

    /// A scratch directory beside this root, for something that is not part of
    /// the tree `init` reads.
    ///
    /// A published artifact under the root would join the tree that
    /// `corpus_root::propose` walks, so it goes outside rather than inside.
    fn beside(&self, label: &str) -> PathBuf {
        let at = self.at.with_file_name(format!(
            "{}-{label}",
            self.at
                .file_name()
                .expect("the scratch root is named")
                .to_string_lossy()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the scratch directory is made");
        self.beside.borrow_mut().push(at.clone());
        at
    }

    fn write(&self, relative: &str, body: &str) {
        std::fs::write(self.at.join(relative), body).expect("the file writes");
    }

    /// One run of the built binary over this root, with an optional path
    /// argument, returning the status and standard error.
    ///
    /// The two streams are kept apart, because a verb of this engine writes its
    /// report to one and its account of a refusal to the other.
    fn run(&self, verb: &[&str], argument: Option<&Path>) -> (Option<i32>, String) {
        let mut command = Command::new(env!("CARGO_BIN_EXE_headwater"));
        command.args(verb);
        if let Some(path) = argument {
            command.arg(path);
        }
        let output = command
            .arg("--root")
            .arg(&self.at)
            .output()
            .expect("the binary runs");
        (
            output.status.code(),
            String::from_utf8_lossy(&output.stderr).into_owned(),
        )
    }
}

/// The version a package manifest declares at the top level, read rather than
/// written.
///
/// The assertion on the count is the point of the helper. A manifest that stops
/// declaring a version at the top level, or that declares two, fails here and
/// names what it found, rather than silently answering with the wrong line.
fn declared_version_at(manifest: &Path) -> String {
    let body = std::fs::read_to_string(manifest)
        .unwrap_or_else(|error| panic!("{} reads: {error}", manifest.display()));
    let lines: Vec<&str> = body
        .lines()
        .filter(|line| line.starts_with("version:"))
        .collect();
    assert_eq!(
        lines.len(),
        1,
        "{} declares one version at the top level, and it declares {}",
        manifest.display(),
        lines.len()
    );
    lines[0].trim_start_matches("version:").trim().to_string()
}

/// The version this repository's maintained source of `headwater/standard`
/// declares.
fn maintained_version() -> String {
    declared_version_at(&repository().join("taxonomy-source/headwater-standard/package.yml"))
}

/// `taxonomy publish --from` over this repository's maintained source, giving
/// back the digest the report printed.
///
/// The digest is read out of the report rather than written here, so a change to
/// the package moves this case with it. `publish.rs` holds what the verb writes
/// to disk; this reads the one line the report tells a consumer to pin, and it
/// names `taxonomy-source/headwater-standard/` for the reason that target
/// states: it is the maintained source, and `.headwater/packages/headwater-standard/` is a
/// vendored artifact that `publish` refuses.
fn publish_maintained_source_into(out: &Path) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .arg("taxonomy")
        .arg("publish")
        .arg("--from")
        .arg(repository().join("taxonomy-source/headwater-standard"))
        .arg("--out")
        .arg(out)
        .arg("--root")
        .arg(repository())
        .output()
        .expect("the binary runs");
    assert_eq!(
        output.status.code(),
        Some(0),
        "the artifact publishes:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = String::from_utf8_lossy(&output.stdout).into_owned();
    let stated: Vec<&str> = report
        .lines()
        .filter_map(|line| line.trim().strip_prefix("digest "))
        .collect();
    assert_eq!(
        stated.len(),
        1,
        "the publish report states one digest, and it states {}:\n{report}",
        stated.len()
    );
    stated[0].to_string()
}

/// The declaration of a tree with no package under `.headwater/packages/`.
///
/// This is the first-run state that [distribution and federation](../../../../docs/spec/distribution-and-federation.md) calls the surface `init` is for,
/// and it is the state the tutorial runs its step 2 in. Every byte of it is a
/// literal in the verb, so every byte of it is asserted.
#[test]
fn the_declaration_of_a_tree_with_no_package_is_written_byte_for_byte() {
    let root = Root::over("declaration-no-package");
    root.init();
    let expected = format!(
        "{DECLARATION_HEAD}{NO_PACKAGE_VERSION}{DECLARATION_TAIL}{}{DECLARATION_CORPUS}",
        engine_line()
    );
    assert_eq!(
        root.read(".headwater/taxonomy.yml"),
        expected,
        "the declaration `headwater init` writes on a blank tree"
    );
}

/// The overlay, which is one arm and carries no package-dependent byte.
#[test]
fn the_overlay_is_written_byte_for_byte() {
    let root = Root::over("overlay");
    root.init();
    assert_eq!(
        root.read(".headwater/overlay.yml"),
        OVERLAY,
        "the overlay `headwater init` writes"
    );
}

/// The declaration of a tree that carries the package, which pins the version
/// the package declares.
///
/// The version is read out of the manifest this case copied. A literal here
/// would go stale on the next bump of the package, which is what #427 did to
/// the tutorial: six mentions moved, one stayed, and every step from 5 to 16
/// failed on a document that was right.
#[test]
fn the_declaration_of_a_tree_with_a_package_pins_the_version_that_package_declares() {
    let root = Root::with_package("declaration-with-package");
    let version = root.declared_version();
    root.init();
    let expected = format!(
        "{DECLARATION_HEAD}  version: {version}\n{DECLARATION_TAIL}{}{DECLARATION_CORPUS}",
        engine_line()
    );
    assert_eq!(
        root.read(".headwater/taxonomy.yml"),
        expected,
        "the declaration `headwater init` writes over a package it found"
    );
    assert!(
        !expected.contains("0.0.0"),
        "a package on the tree replaces the interview stub rather than joining it"
    );
}

/// `add: {}` is the last line of the overlay.
///
/// `.claude/tutorial/drive.py` asserts the same thing and then splices the
/// reader's edit in at that offset, so anything appended after it breaks a
/// driver assertion rather than an output block, and re-recording the block
/// does not repair it. Held here as well, so that a break points at the verb.
#[test]
fn the_last_line_of_the_overlay_is_the_line_the_tutorial_replaces() {
    let root = Root::over("overlay-last-line");
    root.init();
    let overlay = root.read(".headwater/overlay.yml");
    assert!(
        overlay.trim_end_matches('\n').ends_with("add: {}"),
        "the last line of the overlay is `add: {{}}`, and the tutorial replaces it in place:\n{}",
        overlay
            .lines()
            .rev()
            .take(3)
            .collect::<Vec<&str>>()
            .join("\n")
    );
}

/// The route the declaration names, run rather than read.
///
/// # Why this case exists
///
/// Every other case in this file asserts that the declaration *says*
/// something. None of them runs a command it names, so the comment `init`
/// writes was a claim about this engine sitting in a string literal, checked
/// only against a copy of itself in this file. [#641] is what that costs: the
/// comment stated one requirement for two routes that need different fields,
/// an adopter who did exactly what it said met `nothing pins this artifact`,
/// and both copies agreed with each other the whole time.
///
/// `.claude/tutorial/fixtures.sh` does not cover it either. The tutorial takes
/// the copy route, so `taxonomy vendor` is outside the population that suite
/// runs.
///
/// So this case reads the instruction out of the file the verb just wrote,
/// performs it, and runs the command the file names. It publishes a real
/// artifact from this repository's own maintained source rather than a
/// synthetic one, for the reason `publish.rs` states beside the same source:
/// the manifest of a small stand-in does not reach the paths a real one does.
///
/// # What it asserts, and in the order an adopter meets it
///
/// The declaration names a `digest` field. `taxonomy vendor` accepts the
/// artifact once that field carries the digest the publisher printed.
/// `taxonomy resolve` then gets past the version, which is the second field
/// the vendor route needs and the one the comment used to name alone.
///
/// `resolve` still refuses after all of that, and that refusal is by design:
/// it is the interview asking this corpus for an identifier namespace, which
/// no engine can answer off a tree. This case asserts the refusal is no longer
/// the version one.
///
/// [#641]: https://github.com/headwater-ai/headwater/issues/641
#[test]
fn the_vendor_route_the_declaration_names_reaches_a_resolved_version() {
    let root = a_root_the_vendor_route_reached("vendor-route");

    let (_, stderr) = root.run(&["taxonomy", "resolve"], None);
    assert!(
        !stderr.contains("this takes headwater/standard"),
        "`headwater taxonomy resolve` is past the version the vendor route also needs:\n{stderr}"
    );
}

/// A root that `init` wrote and that the vendor route the declaration names has
/// carried as far as a package on disk at the pinned version.
///
/// This is the setup of the two cases below it, extracted rather than typed
/// twice. Every edit in it is read out of a file the verb wrote, so a verb that
/// stops writing one of those lines fails here.
fn a_root_the_vendor_route_reached(label: &str) -> Root {
    let root = Root::over(label);
    let artifact = root.beside("artifact");
    let digest = publish_maintained_source_into(&artifact);
    root.init();

    // The edit the comment instructs, taken from the file rather than written
    // here: the commented `digest` line the declaration carries is the only
    // hint an adopter has that the field exists, so a declaration that stops
    // carrying it fails here rather than one command later in their tree.
    let declaration = root.read(".headwater/taxonomy.yml");
    let commented = declaration
        .lines()
        .find(|line| line.trim_start().starts_with("# digest:"))
        .unwrap_or_else(|| {
            panic!(
                "the declaration names the field `taxonomy vendor` reads, and it names none of \
                 these:\n{declaration}"
            )
        });
    let version = maintained_version();
    let pinned = declaration
        .replace(commented, &format!("  digest: {digest}"))
        .replace("  version: 0.0.0\n", &format!("  version: {version}\n"));
    assert!(
        pinned.contains(&format!("  digest: {digest}\n")),
        "the commented line is replaced by the pin:\n{pinned}"
    );
    root.write(".headwater/taxonomy.yml", &pinned);

    let (code, stderr) = root.run(&["taxonomy", "vendor"], Some(&artifact));
    assert_eq!(
        code,
        Some(0),
        "`headwater taxonomy vendor` accepts the artifact the declaration pins:\n{stderr}"
    );
    assert_eq!(
        declared_version_at(
            &root
                .at
                .join(".headwater/packages/headwater-standard/package.yml")
        ),
        version,
        "the vendored package is the one the declaration pins"
    );
    root
}

/// The example the overlay prints under `INTERVIEW 2`, lifted out of the file
/// `init` wrote and given back with the comment prefix and the common indent
/// removed.
///
/// # Why it is read rather than typed
///
/// The case below runs these lines. A case that retyped them would pass forever
/// whatever the template said, which is the defect `OVERLAY` above has on its
/// own: a string literal held against a copy of itself. Reading them here makes
/// the template the thing under test.
///
/// The example lines are the ones this block indents past its prose: a comment
/// line of the block carries one space after the `#`, and an example line
/// carries three or more. The panic is the second half of the mechanism —
/// a template that stopped printing an example would otherwise hand back an
/// empty patch, and the case would then be asserting something else.
fn the_interview_2_example(overlay: &str) -> String {
    let block: Vec<&str> = overlay
        .lines()
        .skip_while(|line| !line.starts_with("# INTERVIEW 2"))
        .skip(1)
        .take_while(|line| !line.starts_with("# INTERVIEW"))
        .collect();
    let example: Vec<&str> = block
        .iter()
        .filter_map(|line| line.strip_prefix('#'))
        .filter(|rest| rest.starts_with("   "))
        .collect();
    assert!(
        !example.is_empty(),
        "the overlay prints an example under `INTERVIEW 2`, and it prints none of these:\n{overlay}"
    );
    let indent = example
        .iter()
        .map(|line| line.len() - line.trim_start().len())
        .min()
        .expect("the example is not empty");
    example
        .iter()
        .map(|line| format!("{}\n", &line[indent..]))
        .collect()
}

/// The example the overlay hands an adopter resolves.
///
/// # The defect this case exists for
///
/// [#659]. `INTERVIEW 2` asks the corpus what identifies a document, and the
/// example under it was the only answer an adopter reading that file ever saw.
/// It answered nothing twice over: it declared a scheme of its own and never
/// the namespace that `headwater/standard` leaves to the corpus, so `resolve`
/// refused with `carries no namespace after resolution`; and it stated
/// `kinds.<kind>.identifier` under `add` over a kind the package already gives
/// an identifier, which `resolve` refuses on its own terms. Neither refusal
/// moves the other, so the example had to be repaired in both places at once.
///
/// The case that precedes this one is [#641]'s, and it stops one refusal short:
/// it asserts `resolve` is past the version and lets the namespace refusal
/// stand, because that refusal is by design. This case is the continuation. It
/// performs the overlay's own instruction and asserts `resolve` writes a lock.
///
/// # Why it extracts rather than retypes
///
/// See `the_interview_2_example`. Reverting the template to the example this
/// case was written against fails here with the refusal above, which is the
/// discriminator a retyped copy would not have.
///
/// [#641]: https://github.com/headwater-ai/headwater/issues/641
/// [#659]: https://github.com/headwater-ai/headwater/issues/659
#[test]
fn the_overlay_example_the_interview_prints_reaches_a_lock() {
    let root = a_root_the_vendor_route_reached("interview-example");

    let overlay = root.read(".headwater/overlay.yml");
    assert!(
        overlay.trim_end_matches('\n').ends_with("add: {}"),
        "the overlay ends with the line the example replaces:\n{overlay}"
    );
    let patched = format!(
        "{}{}",
        overlay.trim_end_matches('\n').trim_end_matches("add: {}"),
        the_interview_2_example(&overlay)
    );
    root.write(".headwater/overlay.yml", &patched);

    // The other half of the instruction: the overlay sends the reader to the
    // `namespace` line of the declaration, which `init` writes as a comment.
    assert!(
        overlay.contains("# line under `corpus:` in `.headwater/taxonomy.yml` answers it once"),
        "the interview says where the namespace goes:\n{overlay}"
    );
    let declaration = root.read(".headwater/taxonomy.yml");
    let commented = "  # namespace: ACME\n";
    assert_eq!(
        declaration.matches(commented).count(),
        1,
        "the declaration holds the line, commented:\n{declaration}"
    );
    root.write(
        ".headwater/taxonomy.yml",
        &declaration.replace(commented, "  namespace: ACME\n"),
    );

    let (code, stderr) = root.run(&["taxonomy", "resolve"], None);
    assert_eq!(
        code,
        Some(0),
        "the example `INTERVIEW 2` prints resolves:\n{stderr}\nthe overlay it was run \
         against:\n{patched}"
    );
}

/// Every identifier scheme a resolved lock declares, each with the namespace
/// it carries, read from the lock rather than typed here.
///
/// A scheme is a key at four spaces of indent under `  identifier_schemes:`,
/// and its namespace is `namespace:` at six spaces under it. A scheme with no
/// such line carries `None`.
fn the_scheme_namespaces_of(lock: &str) -> Vec<(String, Option<String>)> {
    let mut schemes: Vec<(String, Option<String>)> = Vec::new();
    let mut inside = false;
    for line in lock.lines() {
        if line == "  identifier_schemes:" {
            inside = true;
            continue;
        }
        if !inside {
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        if !line.trim().is_empty() && indent <= 2 {
            break;
        }
        if indent == 4 {
            if let Some(name) = line.trim().strip_suffix(':') {
                schemes.push((name.to_string(), None));
            }
        } else if indent == 6 {
            if let Some(value) = line.trim().strip_prefix("namespace:") {
                if let Some(last) = schemes.last_mut() {
                    last.1 = Some(value.trim().trim_matches('"').to_string());
                }
            }
        }
    }
    schemes
}

/// One `namespace:` line at the top of the overlay covers every scheme of every
/// bundle the adopter selects.
///
/// # The defect this case exists for
///
/// [#2029]. An outside trial selected bundles after `init`, and `resolve`
/// refused once for each scheme the selection brought, nine times, each time
/// asking for the same value. The only remedy was one
/// `identifier_schemes.<s>.namespace` line per scheme, and each bundle selected
/// later brought the refusal back for every scheme it added.
///
/// # What it holds
///
/// Two bundles of the maintained package, `brd-prd` and `standards-spec`, with
/// the base's `decision_id`, leave the namespace unset on six schemes. The
/// control half runs first: with no namespace, `resolve` refuses six times, so
/// the selection reached the bundles' schemes. Then one top-level
/// `namespace: ACME` is added, `resolve` writes a lock, and every scheme the
/// lock declares carries `namespace: ACME`.
///
/// [#2029]: https://github.com/headwater-ai/headwater/issues/2029
#[test]
fn one_corpus_namespace_covers_every_scheme_of_two_selected_bundles() {
    let root = a_root_the_vendor_route_reached("corpus-namespace");

    let declaration = root.read(".headwater/taxonomy.yml");
    assert!(
        declaration.contains("  bundles: []\n"),
        "the declaration selects no bundle yet:\n{declaration}"
    );
    root.write(
        ".headwater/taxonomy.yml",
        &declaration.replace("  bundles: []\n", "  bundles: [brd-prd, standards-spec]\n"),
    );

    // The control: the overlay `init` wrote, with no namespace anywhere.
    let overlay = root.read(".headwater/overlay.yml");
    assert!(
        overlay.trim_end_matches('\n').ends_with("add: {}"),
        "the overlay ends with an empty `add`:\n{overlay}"
    );
    let (code, stderr) = root.run(&["taxonomy", "resolve"], None);
    assert_ne!(
        code,
        Some(0),
        "a selection that leaves every namespace unset is refused:\n{stderr}"
    );
    let refused = stderr
        .matches("carries no namespace after resolution")
        .count();
    assert_eq!(
        refused, 6,
        "the selection reaches six schemes that leave the namespace unset, one refusal \
         each:\n{stderr}"
    );
    assert!(
        stderr.contains("Write `namespace: <PREFIX>` under `corpus:` in `.headwater/taxonomy.yml`"),
        "the refusal names the one-line remedy:\n{stderr}"
    );

    // The same line at the top of the overlay, which the refusal names second.
    root.write(
        ".headwater/overlay.yml",
        &format!("{}\nnamespace: ACME\n", overlay.trim_end_matches('\n')),
    );
    let (code, stderr) = root.run(&["taxonomy", "resolve"], None);
    assert_eq!(
        code,
        Some(0),
        "one corpus namespace covers every scheme of the selection:\n{stderr}"
    );
    assert!(
        !stderr.contains("carries no namespace"),
        "no scheme is refused for its namespace:\n{stderr}"
    );

    let lock = root.read(".headwater/taxonomy.lock");
    let schemes = the_scheme_namespaces_of(&lock);
    assert_eq!(
        schemes.len(),
        6,
        "the lock declares the six schemes of the selection:\n{schemes:?}"
    );
    for (scheme, namespace) in &schemes {
        assert_eq!(
            namespace.as_deref(),
            Some("ACME"),
            "`identifier_schemes.{scheme}` carries the corpus namespace in the lock"
        );
    }
}

/// The members of `shelves.<shelf>` in a resolved lock, read from the lock
/// rather than typed here: a shelf is a key at four spaces of indent under
/// `  shelves:`, and its members sit at six.
fn the_shelf_members_of(lock: &str, shelf: &str) -> Vec<(String, String)> {
    let mut members = Vec::new();
    let mut inside_shelves = false;
    let mut inside = false;
    for line in lock.lines() {
        if line == "  shelves:" {
            inside_shelves = true;
            continue;
        }
        if !inside_shelves {
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        if !line.trim().is_empty() && indent <= 2 {
            break;
        }
        if indent == 4 {
            inside = line.trim() == format!("{shelf}:");
        } else if inside && indent == 6 {
            if let Some((key, value)) = line.trim().split_once(':') {
                members.push((
                    key.to_string(),
                    value
                        .trim()
                        .trim_matches('"')
                        .trim_matches('\'')
                        .to_string(),
                ));
            }
        }
    }
    members
}

/// The overlay lines the next case adds, the same bytes in every corpus except
/// the `namespace:` line.
const NAMESPACED_SHELF: &str = "override:\n  shelves.decisions.path: \"docs/decisions/{namespace_lower}-*.md\"\n  shelves.decisions.layout: \"{namespace_lower}-{seq:04d}-{slug}.md\"\n";

/// One overlay text names the decision files of each corpus by that corpus's
/// own namespace.
///
/// # The defect this case exists for
///
/// [#2339]. An organization that shares one taxonomy across many repositories
/// names its decision files `acme-0001-…` in one and `beta-0001-…` in
/// another. Before this change a shelf could not write the corpus namespace:
/// `{namespace_lower}-*.md` was refused at `resolve` as a placeholder inside a
/// segment, so every repository overrode its decision shelf by hand to change
/// one word.
///
/// # What it holds
///
/// Two scratch corpora take the same overlay lines, byte for byte, except the
/// `namespace:` line. After `taxonomy resolve`, the lock of each carries the
/// literal path and layout of its own namespace. `new decision` under `ACME`
/// writes `docs/decisions/acme-0001-a-first-one.md`, and `check --strict`
/// passes. Then the namespace changes with no resolve, and `check` refuses the
/// lock as stale: the namespace is a line of the overlay, which the lock
/// already hashes, so no new stale clause is needed.
///
/// [#2339]: https://github.com/headwater-ai/headwater/issues/2339
#[test]
fn one_overlay_text_names_each_corpus_decision_files_by_its_own_namespace() {
    let mut roots = Vec::new();
    for (label, namespace, lower) in [
        ("shelf-namespace-acme", "ACME", "acme"),
        ("shelf-namespace-beta", "BETA", "beta"),
    ] {
        let root = a_root_the_vendor_route_reached(label);
        let overlay = root.read(".headwater/overlay.yml");
        assert!(
            overlay.trim_end_matches('\n').ends_with("add: {}"),
            "the overlay ends with an empty `add`:\n{overlay}"
        );
        assert!(
            !overlay.lines().any(|line| line == "override:"),
            "the overlay `init` wrote carries no `override` of its own:\n{overlay}"
        );
        root.write(
            ".headwater/overlay.yml",
            &format!(
                "{}\n{NAMESPACED_SHELF}namespace: {namespace}\n",
                overlay.trim_end_matches('\n')
            ),
        );
        let (code, stderr) = root.run(&["taxonomy", "resolve"], None);
        assert_eq!(
            code,
            Some(0),
            "a shelf that writes the corpus namespace resolves under {namespace}:\n{stderr}"
        );

        let members = the_shelf_members_of(&root.read(".headwater/taxonomy.lock"), "decisions");
        let member = |name: &str| {
            members
                .iter()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value.clone())
        };
        assert_eq!(
            member("path").as_deref(),
            Some(format!("docs/decisions/{lower}-*.md").as_str()),
            "the lock carries the literal path under {namespace}: {members:?}"
        );
        assert_eq!(
            member("layout").as_deref(),
            Some(format!("{lower}-{{seq:04d}}-{{slug}}.md").as_str()),
            "the lock carries the literal layout under {namespace}: {members:?}"
        );
        roots.push(root);
    }

    let acme = &roots[0];
    let (code, stderr) = acme.run(&["new", "decision", "--title", "A first one"], None);
    assert_eq!(code, Some(0), "`new decision` writes under ACME:\n{stderr}");
    assert!(
        acme.at
            .join("docs/decisions/acme-0001-a-first-one.md")
            .is_file(),
        "`new decision` names the file by the filled layout:\n{stderr}"
    );
    let (code, stderr) = acme.run(&["check", "--strict"], None);
    assert_eq!(
        code,
        Some(0),
        "the corpus with its first decision passes the strict check:\n{stderr}"
    );

    // The namespace moves with no resolve: the lock is stale.
    let overlay = acme.read(".headwater/overlay.yml");
    acme.write(
        ".headwater/overlay.yml",
        &overlay.replace("namespace: ACME\n", "namespace: BETA\n"),
    );
    // `check` writes its findings to standard output, which `Root::run` does
    // not return.
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(["check", "--strict", "--root"])
        .arg(&acme.at)
        .output()
        .expect("the binary runs");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_ne!(
        output.status.code(),
        Some(0),
        "a moved namespace with no resolve fails:\n{stdout}"
    );
    assert!(
        stdout.contains("taxonomy.lock.stale"),
        "the refusal is the stale lock:\n{stdout}"
    );
}

/// Every kind a resolved lock declares that is not `abstract`, read from the
/// lock rather than typed here.
///
/// A typed list passes forever, whatever kinds the package goes on to declare.
/// This reads the `kinds` block of the lock line by line: a kind is a key at
/// four spaces of indent, and it is abstract when `abstract: true` sits at six
/// spaces under it.
fn the_concrete_kinds_of(lock: &str) -> Vec<String> {
    let mut kinds: Vec<(String, bool)> = Vec::new();
    let mut inside = false;
    for line in lock.lines() {
        if line == "  kinds:" {
            inside = true;
            continue;
        }
        if !inside {
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        if !line.trim().is_empty() && indent <= 2 {
            break;
        }
        if indent == 4 {
            if let Some(name) = line.trim().strip_suffix(':') {
                kinds.push((name.to_string(), false));
            }
        } else if indent == 6 && line.trim() == "abstract: true" {
            if let Some(last) = kinds.last_mut() {
                last.1 = true;
            }
        }
    }
    kinds
        .into_iter()
        .filter(|(_, is_abstract)| !is_abstract)
        .map(|(name, _)| name)
        .collect()
}

/// Every kind the adopted package declares scaffolds, or its refusal prints the
/// overlay block that makes it scaffold.
///
/// # The defect this case exists for
///
/// [#1264]. An adopter who vendored `headwater/standard` and added the one
/// namespace line the tutorial asks for could write a decision, and
/// `headwater new specification` refused. The refusal named a key and nothing
/// else: not the file, not the section, not the scheme the key must name, and
/// not that the scheme needs a namespace for `resolve` to accept it.
///
/// # What it holds
///
/// For each concrete kind read from the lock, `new` succeeds, or its standard
/// error carries lines that open with `identifier_schemes.` or `kinds.`. Those
/// lines are appended verbatim under `add:`, and then `resolve` and the same
/// `new` both have to succeed. A block that omits the namespace, or proposes a
/// pattern that overlaps a scheme already resolved, fails at `resolve`.
///
/// [#1264]: https://github.com/headwater-ai/headwater/issues/1264
#[test]
fn every_kind_the_adopted_package_declares_scaffolds_or_its_refusal_prints_the_overlay_block_that_makes_it_scaffold(
) {
    let root = a_root_the_vendor_route_reached("every-kind-scaffolds");

    // The tutorial's adoption: the one namespace the package leaves to the
    // corpus, and nothing else.
    let overlay = root.read(".headwater/overlay.yml");
    assert!(
        overlay.trim_end_matches('\n').ends_with("add: {}"),
        "the overlay ends with the line the tutorial replaces:\n{overlay}"
    );
    let adopted = format!(
        "{}add:\n  identifier_schemes.decision_id.namespace: ACME\n",
        overlay.trim_end_matches('\n').trim_end_matches("add: {}")
    );
    root.write(".headwater/overlay.yml", &adopted);
    let (code, stderr) = root.run(&["taxonomy", "resolve"], None);
    assert_eq!(code, Some(0), "the tutorial's adoption resolves:\n{stderr}");

    let kinds = the_concrete_kinds_of(&root.read(".headwater/taxonomy.lock"));
    assert!(
        kinds.iter().any(|kind| kind == "specification"),
        "the lock declares the kind this case was written for, among {kinds:?}"
    );

    for kind in &kinds {
        let new = ["new", kind.as_str(), "--title", "A first one"];
        let (code, stderr) = root.run(&new, None);
        if code == Some(0) {
            continue;
        }
        let block: Vec<&str> = stderr
            .lines()
            .filter(|line| {
                let line = line.trim_start();
                line.starts_with("identifier_schemes.") || line.starts_with("kinds.")
            })
            .collect();
        assert!(
            !block.is_empty(),
            "`new {kind}` refuses and prints no overlay block to add:\n{stderr}"
        );

        let overlay = root.read(".headwater/overlay.yml");
        let patched = format!("{}{}\n", overlay, block.join("\n"));
        root.write(".headwater/overlay.yml", &patched);
        let (code, resolve_stderr) = root.run(&["taxonomy", "resolve"], None);
        assert_eq!(
            code,
            Some(0),
            "the block `new {kind}` printed resolves:\n{resolve_stderr}\nthe refusal:\n{stderr}\n\
             the overlay:\n{patched}"
        );
        let (code, again) = root.run(&new, None);
        assert_eq!(
            code,
            Some(0),
            "`new {kind}` succeeds once its printed block resolves:\n{again}"
        );
    }
}

/// The argument `taxonomy vendor` takes, as the interface contract states it.
///
/// `docs/interfaces/headwater-taxonomy.md` is the contract for the verb, so the
/// placeholder `init` prints is held to that row rather than to a copy of it in
/// this file. A contract that renames the argument moves this case with it.
fn the_vendor_argument_the_contract_states() -> String {
    let contract =
        std::fs::read_to_string(repository().join("docs/interfaces/headwater-taxonomy.md"))
            .expect("the interface contract reads");
    let rows: Vec<String> = contract
        .lines()
        .filter_map(|line| line.strip_prefix("| `vendor [<"))
        .filter_map(|rest| {
            rest.split_once('>')
                .map(|(argument, _)| argument.to_string())
        })
        .collect();
    assert_eq!(
        rows.len(),
        1,
        "the contract states one `vendor` row, and it states {}",
        rows.len()
    );
    rows[0].clone()
}

/// Every argument placeholder that follows `headwater taxonomy vendor` in `text`.
fn vendor_placeholders(text: &str) -> Vec<String> {
    let squeezed = text
        .lines()
        .map(|line| line.trim_start().trim_start_matches('#').trim())
        .collect::<Vec<_>>()
        .join(" ");
    squeezed
        .match_indices("headwater taxonomy vendor <")
        .filter_map(|(at, marker)| {
            squeezed[at + marker.len()..]
                .split_once('>')
                .map(|(argument, _)| argument.to_string())
        })
        .collect()
}

/// Pack a published artifact directory into the zip `release-taxonomy.yml`
/// uploads: every member at the root of the archive, deflated.
///
/// A copy of the helper of the same name in `publish.rs`. Two targets of one
/// crate share no module unless one is written for them, and `tests/common`
/// carries nothing about a published artifact.
#[cfg(feature = "fetch")]
fn zipped(artifact: &Path) -> Vec<u8> {
    use std::io::Write;
    let mut members = Vec::new();
    let mut pending = vec![artifact.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(&dir).expect("the artifact directory reads") {
            let path = entry.expect("the entry reads").path();
            if path.is_dir() {
                pending.push(path);
            } else {
                members.push(path);
            }
        }
    }
    members.sort();
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for path in members {
        let name = path
            .strip_prefix(artifact)
            .expect("under the artifact")
            .to_str()
            .expect("the path is UTF-8")
            .replace('\\', "/");
        writer.start_file(name, options).expect("the member starts");
        writer
            .write_all(&std::fs::read(&path).expect("the member reads"))
            .expect("the member writes");
    }
    writer.finish().expect("the archive closes").into_inner()
}

/// Serve `body` at `/<name>` on 127.0.0.1 for as long as the test process
/// lives, and give back the location. `headwater-fetch` takes plain `http`
/// to a loopback host alone, so the suite reaches no other host.
#[cfg(feature = "fetch")]
fn serve(name: &str, body: Vec<u8>) -> String {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a loopback port binds");
    let location = format!(
        "http://{}/{name}",
        listener.local_addr().expect("the port reads")
    );
    let wanted = format!("/{name}");
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut request = [0_u8; 4096];
            let read = stream.read(&mut request).unwrap_or(0);
            let line = String::from_utf8_lossy(&request[..read]).to_string();
            let found = line.split_whitespace().nth(1) == Some(wanted.as_str());
            let (head, payload): (String, &[u8]) = if found {
                (
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    ),
                    &body,
                )
            } else {
                (
                    "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                        .to_string(),
                    &[],
                )
            };
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(payload);
        }
    });
    location
}

/// The vendor route `init` names takes the location a release publishes.
///
/// # Why this case exists
///
/// `HW-OBL-0085` recorded that this engine fetched no package, and `init`
/// said so in both messages of its no-package arm. [#959] gave
/// `taxonomy vendor` a location, so that sentence became false and the remedy
/// named `<dir>` alone. An adopter with no copy of the artifact on disk read
/// that they had to fetch and unpack it by other means. This is the #271 and
/// [#641] failure again: the first verb an adopter runs states a remedy that
/// does not match the binary in front of them.
///
/// # What it asserts
///
/// Both messages name the argument the interface contract states for the
/// verb. The case then takes that route as a reader would. It pins the digest
/// in the field the declaration names, and it vendors from a zip served on
/// 127.0.0.1 in the place of the placeholder. `taxonomy resolve` then gets
/// past the version, as the case above asserts for the directory form.
///
/// [#641]: https://github.com/headwater-ai/headwater/issues/641
/// [#959]: https://github.com/headwater-ai/headwater/issues/959
#[cfg(feature = "fetch")]
#[test]
fn the_vendor_route_init_names_takes_the_location_a_release_publishes() {
    let root = Root::over("vendor-location");
    let artifact = root.beside("artifact");
    let digest = publish_maintained_source_into(&artifact);

    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(["init", "--root"])
        .arg(&root.at)
        .output()
        .expect("the binary runs");
    assert_eq!(
        output.status.code(),
        Some(0),
        "`headwater init` writes both files"
    );
    let report = String::from_utf8_lossy(&output.stdout).into_owned();
    let declaration = root.read(".headwater/taxonomy.yml");

    let argument = the_vendor_argument_the_contract_states();
    assert_eq!(
        vendor_placeholders(&declaration),
        vec![argument.clone()],
        "the declaration names `headwater taxonomy vendor <{argument}>`, the argument the \
         contract states:\n{declaration}"
    );
    // The report names the command itself, with the address and the digest
    // of the last released package (#2391, HW-DR-0170).
    assert!(
        report.contains(&format!(
            "  1. {}\n",
            headwater_resolve::first_run::vendor_command()
        )),
        "the printed report names the `vendor` command with its address:\n{report}"
    );
    for (name, text) in [
        ("the printed report", &report),
        ("the declaration", &declaration),
    ] {
        assert!(
            !text.contains("fetches one"),
            "{name} no longer says that nothing fetches a package:\n{text}"
        );
    }

    let version = maintained_version();
    let commented = declaration
        .lines()
        .find(|line| line.trim_start().starts_with("# digest:"))
        .expect("the declaration names the field `taxonomy vendor` reads");
    let pinned = declaration
        .replace(commented, &format!("  digest: {digest}"))
        .replace("  version: 0.0.0\n", &format!("  version: {version}\n"));
    root.write(".headwater/taxonomy.yml", &pinned);

    let location = serve(
        &format!("headwater-standard-{version}.zip"),
        zipped(&artifact),
    );
    let (code, stderr) = root.run(&["taxonomy", "vendor", location.as_str()], None);
    assert_eq!(
        code,
        Some(0),
        "`headwater taxonomy vendor <{argument}>` accepts the location a release \
         publishes:\n{stderr}"
    );
    assert_eq!(
        declared_version_at(
            &root
                .at
                .join(".headwater/packages/headwater-standard/package.yml")
        ),
        version,
        "the fetched package is the one the declaration pins"
    );

    let (_, stderr) = root.run(&["taxonomy", "resolve"], None);
    assert!(
        !stderr.contains("this takes headwater/standard"),
        "`headwater taxonomy resolve` is past the version after a fetch:\n{stderr}"
    );
}

/// The digest the declaration under `root` pins, read through the parser every
/// verb reads it with rather than grepped out of the text.
fn pinned_digest(root: &Root) -> Option<String> {
    headwater_resolve::package::consumer(&root.at)
        .unwrap_or_else(|errors| panic!("the declaration reads: {errors:?}"))
        .digest
}

/// `taxonomy vendor --expect` records the pin it verified, so the next clone
/// does not refuse.
///
/// # Why this case exists
///
/// [#641] was an adopter who named the one command a guide gave them and met
/// `nothing pins this artifact` on the next run. `--expect` verified the
/// artifact, installed it and exited 0, and left the declaration without a
/// `digest`, so the identical next run with no flag refused. The owner ruled
/// in [#1063] that `vendor --expect` writes the value it verified into
/// `.headwater/taxonomy.yml` when no pin is declared there.
///
/// # What it asserts, in the order an adopter meets it
///
/// `init`, then `vendor <artifact> --expect <digest>`, leaves a declaration
/// that pins that digest. A second `vendor` with no flag accepts the artifact.
/// `resolve`, once the version is set, gets past the pin and the version.
///
/// [#641]: https://github.com/headwater-ai/headwater/issues/641
/// [#1063]: https://github.com/headwater-ai/headwater/issues/1063
#[test]
fn vendor_with_expect_writes_the_pin_the_next_run_reads() {
    let root = Root::over("vendor-expect-pins");
    let artifact = root.beside("artifact");
    let digest = publish_maintained_source_into(&artifact);
    root.init();
    assert_eq!(pinned_digest(&root), None, "`init` pins nothing");

    let (code, stderr) = root.run(
        &["taxonomy", "vendor", "--expect", digest.as_str()],
        Some(&artifact),
    );
    assert_eq!(
        code,
        Some(0),
        "`vendor --expect` accepts the artifact:\n{stderr}"
    );
    assert_eq!(
        pinned_digest(&root),
        Some(digest.clone()),
        "`vendor --expect` wrote the pin it verified into the declaration:\n{}",
        root.read(".headwater/taxonomy.yml")
    );
    let declaration = root.read(".headwater/taxonomy.yml");
    assert!(
        !declaration.contains("# digest:"),
        "the commented `digest` line is the one the pin replaced:\n{declaration}"
    );

    let (code, stderr) = root.run(&["taxonomy", "vendor"], Some(&artifact));
    assert_eq!(
        code,
        Some(0),
        "the next `vendor`, with no flag, reads the pin the first one wrote:\n{stderr}"
    );
    assert!(
        !stderr.contains("nothing pins this artifact"),
        "the next `vendor` finds a pin:\n{stderr}"
    );

    let version = maintained_version();
    root.write(
        ".headwater/taxonomy.yml",
        &declaration.replace("  version: 0.0.0\n", &format!("  version: {version}\n")),
    );
    let (_, stderr) = root.run(&["taxonomy", "resolve"], None);
    assert!(
        !stderr.contains("digest") && !stderr.contains("this takes headwater/standard"),
        "`taxonomy resolve` is past the pin and the version:\n{stderr}"
    );
}

/// A digest the artifact does not match writes nothing into the declaration.
#[test]
fn vendor_with_a_wrong_expect_leaves_the_declaration_byte_identical() {
    let root = Root::over("vendor-expect-wrong");
    let artifact = root.beside("artifact");
    publish_maintained_source_into(&artifact);
    root.init();
    let before = root.read(".headwater/taxonomy.yml");

    let wrong = format!("sha256:{}", "0".repeat(64));
    let (code, _) = root.run(
        &["taxonomy", "vendor", "--expect", wrong.as_str()],
        Some(&artifact),
    );
    assert_eq!(
        code,
        Some(1),
        "an artifact the digest does not name is refused"
    );
    assert_eq!(
        root.read(".headwater/taxonomy.yml"),
        before,
        "a refused `vendor` writes nothing into the declaration"
    );
}

/// A declared pin is never overwritten, whether `--expect` agrees with it or
/// not.
///
/// A different `--expect` still vendors the artifact that value names, as it
/// did before #1063, and `pin.current` reports the stale declared pin. This
/// case holds the declaration byte-identical under both values.
#[test]
fn vendor_with_expect_never_overwrites_a_declared_pin() {
    let root = Root::over("vendor-expect-declared");
    let artifact = root.beside("artifact");
    let digest = publish_maintained_source_into(&artifact);
    root.init();
    let declaration = root.read(".headwater/taxonomy.yml");
    let commented = declaration
        .lines()
        .find(|line| line.trim_start().starts_with("# digest:"))
        .expect("the declaration names the field `taxonomy vendor` reads");

    for (label, declared) in [
        ("an equal", digest.clone()),
        ("a different", format!("sha256:{}", "a".repeat(64))),
    ] {
        let pinned = declaration.replace(commented, &format!("  digest: {declared}"));
        root.write(".headwater/taxonomy.yml", &pinned);
        let (code, stderr) = root.run(
            &["taxonomy", "vendor", "--expect", digest.as_str()],
            Some(&artifact),
        );
        assert_eq!(
            code,
            Some(0),
            "`vendor --expect` installs the artifact:\n{stderr}"
        );
        // The pin keeps its bytes, and the one line that moves is the
        // placeholder version, which `vendor` writes over (#2391).
        assert_eq!(
            root.read(".headwater/taxonomy.yml"),
            pinned.replace(
                "  version: 0.0.0\n",
                &format!("  version: {}\n", maintained_version())
            ),
            "{label} `--expect` leaves a declared pin byte-identical"
        );
    }
}

/// The fetch path records the pin as the directory path does.
#[cfg(feature = "fetch")]
#[test]
fn vendor_with_expect_from_a_location_writes_the_pin() {
    let root = Root::over("vendor-expect-location");
    let artifact = root.beside("artifact");
    let digest = publish_maintained_source_into(&artifact);
    root.init();

    let location = serve(
        &format!("headwater-standard-{}.zip", maintained_version()),
        zipped(&artifact),
    );
    let (code, stderr) = root.run(
        &[
            "taxonomy",
            "vendor",
            location.as_str(),
            "--expect",
            digest.as_str(),
        ],
        None,
    );
    assert_eq!(
        code,
        Some(0),
        "`vendor <location> --expect` accepts the artifact:\n{stderr}"
    );
    assert_eq!(
        pinned_digest(&root),
        Some(digest),
        "`vendor <location> --expect` wrote the pin it verified:\n{}",
        root.read(".headwater/taxonomy.yml")
    );
}

/// On a declaration with no commented `digest` line, the pin is one line added
/// after `version:` at the indentation of its siblings, and every other byte
/// stays.
#[test]
fn vendor_with_expect_adds_one_line_to_a_declaration_with_no_commented_digest() {
    let root = Root::over("vendor-expect-one-line");
    let artifact = root.beside("artifact");
    let digest = publish_maintained_source_into(&artifact);
    root.init();
    // An authored declaration: the commented line removed, the version set.
    let written = root.read(".headwater/taxonomy.yml");
    let commented = written
        .lines()
        .find(|line| line.trim_start().starts_with("# digest:"))
        .expect("the declaration names the field `taxonomy vendor` reads");
    let before = written.replace(&format!("{commented}\n"), "").replace(
        "  version: 0.0.0\n",
        &format!("  version: {}\n", maintained_version()),
    );
    root.write(".headwater/taxonomy.yml", &before);

    let (code, stderr) = root.run(
        &["taxonomy", "vendor", "--expect", digest.as_str()],
        Some(&artifact),
    );
    assert_eq!(
        code,
        Some(0),
        "`vendor --expect` accepts the artifact:\n{stderr}"
    );
    assert_eq!(pinned_digest(&root), Some(digest.clone()));

    let version_line = before
        .lines()
        .find(|line| line.starts_with("  version:"))
        .expect("the declaration pins a version");
    assert_eq!(
        root.read(".headwater/taxonomy.yml"),
        before.replacen(
            &format!("{version_line}\n"),
            &format!("{version_line}\n  digest: {digest}\n"),
            1
        ),
        "the pin is the one line that moved"
    );
}

/// Where the value of `version:` continues on a deeper line, the pin lands
/// after that line and never inside the value.
///
/// Held for #1063: without the count of deeper lines in `with_pin`, the pin
/// sits between the key and its value, the value then continues the pin, the
/// pin does not read back, and the verb restores the file and exits 1.
#[test]
fn vendor_with_expect_puts_the_pin_after_a_version_value_on_a_deeper_line() {
    let root = Root::over("vendor-expect-deeper-version");
    let artifact = root.beside("artifact");
    let digest = publish_maintained_source_into(&artifact);
    root.init();
    let written = root.read(".headwater/taxonomy.yml");
    let commented = written
        .lines()
        .find(|line| line.trim_start().starts_with("# digest:"))
        .expect("the declaration names the field `taxonomy vendor` reads");
    let version_block = format!("  version:\n    {}\n", maintained_version());
    let before = written
        .replace(&format!("{commented}\n"), "")
        .replace("  version: 0.0.0\n", &version_block);
    assert!(
        before.contains(&version_block),
        "the declaration carries the value on its own line:\n{before}"
    );
    root.write(".headwater/taxonomy.yml", &before);

    let (code, stderr) = root.run(
        &["taxonomy", "vendor", "--expect", digest.as_str()],
        Some(&artifact),
    );
    assert_eq!(
        code,
        Some(0),
        "`vendor --expect` pins a declaration whose version value is on a deeper line:\n{stderr}"
    );
    assert_eq!(pinned_digest(&root), Some(digest.clone()));
    assert_eq!(
        root.read(".headwater/taxonomy.yml"),
        before.replacen(
            &version_block,
            &format!("{version_block}  digest: {digest}\n"),
            1
        ),
        "the pin is one line after the value, and nothing else moved"
    );
}

/// Where the `taxonomy:` block is last in the file and its last line has no
/// newline, the pin is a line of its own.
///
/// Held for #1063: without the newline `with_pin` adds to that last line, the
/// pin joins it, the pin does not read back, and the verb restores the file
/// and exits 1.
#[test]
fn vendor_with_expect_pins_a_last_line_with_no_trailing_newline() {
    let root = Root::over("vendor-expect-no-trailing-newline");
    let artifact = root.beside("artifact");
    let digest = publish_maintained_source_into(&artifact);
    root.init();
    let version = maintained_version();
    let before = format!(
        "corpus:\n  root: docs\n\ntaxonomy:\n  package: headwater/standard\n  bundles: []\n  overlay: .headwater/overlay.yml\n  version: {version}"
    );
    root.write(".headwater/taxonomy.yml", &before);

    let (code, stderr) = root.run(
        &["taxonomy", "vendor", "--expect", digest.as_str()],
        Some(&artifact),
    );
    assert_eq!(
        code,
        Some(0),
        "`vendor --expect` pins a declaration whose last line has no newline:\n{stderr}"
    );
    assert_eq!(pinned_digest(&root), Some(digest.clone()));
    assert_eq!(
        root.read(".headwater/taxonomy.yml"),
        format!("{before}\n  digest: {digest}\n"),
        "the last line gains its newline, and the pin follows it"
    );
}

/// Every comment the adopter wrote keeps its bytes, whatever it says about a
/// digest.
///
/// Only the placeholder line `init` writes is the verb's to replace. The three
/// comments below each begin `# digest:`, and a verify run found a build that
/// replaced the first of them it met: an audit note in the block, a note at
/// column zero above the next key, and a note inside `bundles`, where the edit
/// then did not parse and the verb refused a valid file.
#[test]
fn vendor_with_expect_keeps_every_comment_it_does_not_own() {
    let root = Root::over("vendor-expect-comments");
    let artifact = root.beside("artifact");
    let digest = publish_maintained_source_into(&artifact);
    root.init();
    let before = format!(
        "taxonomy:\n  package: headwater/standard\n  # digest: sha256:0000 was the old pin, \
         keep for audit\n  version: {}\n  bundles:\n    # digest: see the release notes\n    \
         []\n  overlay: .headwater/overlay.yml\n# digest: the upstream pin, see below\ncorpus:\n  \
         root: docs\n",
        maintained_version()
    );
    root.write(".headwater/taxonomy.yml", &before);

    let (code, stderr) = root.run(
        &["taxonomy", "vendor", "--expect", digest.as_str()],
        Some(&artifact),
    );
    assert_eq!(
        code,
        Some(0),
        "`vendor --expect` pins a valid file:\n{stderr}"
    );
    let version_line = format!("  version: {}\n", maintained_version());
    assert_eq!(
        root.read(".headwater/taxonomy.yml"),
        before.replacen(
            &version_line,
            &format!("{version_line}  digest: {digest}\n"),
            1
        ),
        "the pin is one line after `version:`, and every comment stays"
    );
}

/// An edit that does not read back as this pin is undone, byte for byte.
///
/// The version here is one quoted value that crosses a blank line. The edit is
/// by line, so it puts the pin after the first line of that value and inside
/// it. The file then reads back with no pin, and the verb puts the original
/// bytes back rather than leave it.
#[test]
fn a_pin_that_does_not_read_back_leaves_the_declaration_byte_identical() {
    let root = Root::over("vendor-expect-restore");
    let artifact = root.beside("artifact");
    let digest = publish_maintained_source_into(&artifact);
    root.init();
    let before = root
        .read(".headwater/taxonomy.yml")
        .replace("  version: 0.0.0\n", "  version: \"1.0\n\n    .0\"\n")
        .replace(
            "  # digest: sha256:<the digest the publisher printed>\n",
            "",
        );
    root.write(".headwater/taxonomy.yml", &before);

    let (code, stderr) = root.run(
        &["taxonomy", "vendor", "--expect", digest.as_str()],
        Some(&artifact),
    );
    assert_eq!(
        code,
        Some(1),
        "the verb refuses a pin it could not write:\n{stderr}"
    );
    assert!(
        stderr.contains("restored"),
        "the refusal says the file was put back:\n{stderr}"
    );
    assert_eq!(
        root.read(".headwater/taxonomy.yml"),
        before,
        "the declaration is byte for byte what it was"
    );
}

/// A pin written as a list is a declaration that does not read (#2730), so
/// `vendor` with `--expect` installs, says so and edits nothing, and without
/// `--expect` it names the key rather than say that nothing pins the artifact.
#[test]
fn vendor_over_a_pin_of_a_wrong_shape_reads_no_key_and_edits_nothing() {
    let root = Root::over("vendor-digest-list");
    let artifact = root.beside("artifact");
    let digest = publish_maintained_source_into(&artifact);
    root.init();
    let before = root
        .read(".headwater/taxonomy.yml")
        .replace("  version: 0.0.0\n", "  version: 0.0.0\n  digest: []\n");
    root.write(".headwater/taxonomy.yml", &before);
    let installed = root.at.join(".headwater/packages/headwater-standard");

    let (code, stderr) = root.run(&["taxonomy", "vendor"], Some(&artifact));
    assert_eq!(code, Some(1), "no digest is given:\n{stderr}");
    assert!(
        stderr.contains("`taxonomy.digest` takes one `sha256:` digest"),
        "the refusal names the key:\n{stderr}"
    );
    assert!(!installed.exists(), "nothing is installed");

    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(["taxonomy", "vendor", "--expect", digest.as_str()])
        .arg(&artifact)
        .arg("--root")
        .arg(&root.at)
        .output()
        .expect("the binary runs");
    let report = String::from_utf8_lossy(&output.stdout);
    assert_eq!(
        output.status.code(),
        Some(0),
        "the command line gives the pin:\n{report}{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        report.contains(
            ".headwater/taxonomy.yml does not read as a consumer declaration, so nothing was \
             written there"
        ),
        "it says that the declaration does not read:\n{report}"
    );
    assert!(installed.exists(), "it is installed");
    assert_eq!(
        root.read(".headwater/taxonomy.yml"),
        before,
        "the declaration is byte for byte what it was"
    );
}

/// A scratch repository holding `count` Markdown files under each named
/// directory, and nothing under `docs/` unless the list names it.
///
/// It is a [`Root`], so dropping it removes the tree.
fn tree(label: &str, directories: &[(&str, usize)]) -> Root {
    let at =
        std::env::temp_dir().join(format!("headwater-cli-init-{}-{label}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir_all(&at).expect("the scratch root is made");
    for (directory, count) in directories {
        let path = at.join(directory);
        std::fs::create_dir_all(&path).expect("the directory is made");
        for page in 0..*count {
            std::fs::write(path.join(format!("page-{page}.md")), "# a page\n")
                .expect("the page writes");
        }
    }
    Root {
        at,
        beside: std::cell::RefCell::default(),
    }
}

/// One run of `init` over `root` with `arguments`, which must succeed, and
/// its standard output.
fn init_output(root: &Root, arguments: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .arg("init")
        .args(arguments)
        .arg("--root")
        .arg(&root.at)
        .output()
        .expect("the binary runs");
    assert_eq!(
        output.status.code(),
        Some(0),
        "`headwater init` writes both files:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// The `root:` line of the declaration `init` wrote.
fn proposed_root(root: &Root) -> String {
    let declaration = root.read(".headwater/taxonomy.yml");
    let lines: Vec<&str> = declaration
        .lines()
        .filter_map(|line| line.strip_prefix("  root: "))
        .collect();
    assert_eq!(lines.len(), 1, "one root line in:\n{declaration}");
    lines[0].to_string()
}

/// The decisive case of #2392: a directory named for documentation is the
/// root even where another directory holds more Markdown, and the other is
/// printed with its count. log4brains at `17e32021` is this tree at scale:
/// `packages` 48, `docs` 14.
#[test]
fn a_directory_named_docs_is_the_root_beside_more_markdown_elsewhere() {
    let root = tree("named-docs", &[("docs", 2), ("packages", 5)]);
    let output = init_output(&root, &[]);
    assert_eq!(proposed_root(&root), "docs");
    assert!(
        output.contains(
            "\n  corpus root docs (2 Markdown files), the directory named for documentation\n    \
             also found: packages (5)\n    \
             to change it, edit `corpus.root` in `.headwater/taxonomy.yml`\n"
        ),
        "the root, its reason, the runner-up and the key are printed:\n{output}"
    );
}

/// With no directory named for documentation, the most Markdown still wins.
#[test]
fn with_no_named_directory_the_most_markdown_is_the_root() {
    let root = tree("most", &[("specification", 5), ("oteps", 3)]);
    let output = init_output(&root, &[]);
    assert_eq!(proposed_root(&root), "specification");
    assert!(
        output.contains(
            "\n  corpus root specification (5 Markdown files), the directory holding the most \
             Markdown\n    also found: oteps (3)\n"
        ),
        "{output}"
    );
}

/// A tree with one directory of Markdown prints the two lines it printed
/// before #2392, byte for byte. The tutorial's step 2 runs this tree.
#[test]
fn a_tree_with_one_directory_prints_the_root_alone() {
    let root = Root::over("one-directory");
    let output = init_output(&root, &[]);
    assert!(
        output.contains("\nwhat this read off the tree\n  corpus root docs\n  package "),
        "{output}"
    );
    assert!(!output.contains("also found"), "{output}");
}

/// A directory named `docs` that holds no Markdown is not the root, and a
/// directory named `Docs` that holds some is.
#[test]
fn a_named_directory_counts_only_with_markdown_and_without_case() {
    let empty = tree("empty-docs", &[("docs", 0), ("notes", 1)]);
    std::fs::write(empty.at.join("docs/readme.txt"), "text\n").expect("the file writes");
    init_output(&empty, &[]);
    assert_eq!(proposed_root(&empty), "notes");

    let capital = tree("capital-docs", &[("Docs", 1), ("notes", 4)]);
    init_output(&capital, &[]);
    assert_eq!(proposed_root(&capital), "Docs");
}

/// `node_modules`, `vendor` and a dot-directory are never the root and never
/// printed, however much Markdown they hold. After `npm install`,
/// `node_modules` holds the most Markdown of most JavaScript repositories.
#[test]
fn installed_and_hidden_directories_are_neither_the_root_nor_a_runner_up() {
    let root = tree(
        "skipped",
        &[
            ("node_modules", 40),
            ("vendor", 30),
            (".git", 20),
            (".notes", 20),
            ("guides", 2),
            ("src", 1),
        ],
    );
    let output = init_output(&root, &[]);
    assert_eq!(proposed_root(&root), "guides");
    assert!(output.contains("also found: src (1)\n"), "{output}");
    for skipped in ["node_modules", "vendor", ".git", ".notes"] {
        assert!(
            !output.contains(&format!("{skipped} (")),
            "{skipped} is printed:\n{output}"
        );
    }
}

/// The count `init` prints is the count of the census: no depth cap, and no
/// symbolic link followed.
#[cfg(unix)]
#[test]
fn the_printed_count_follows_no_link_and_has_no_depth_cap() {
    let root = tree("count", &[("notes", 1), ("other", 1)]);
    let deep = root.at.join("notes/1/2/3/4/5/6/7/8");
    std::fs::create_dir_all(&deep).expect("the deep directory is made");
    std::fs::write(deep.join("deep.md"), "# deep\n").expect("the page writes");
    let outside = root.beside("outside");
    for page in 0..9 {
        std::fs::write(outside.join(format!("{page}.md")), "# far\n").expect("the page writes");
    }
    std::os::unix::fs::symlink(&outside, root.at.join("notes/linked")).expect("the link is made");
    std::os::unix::fs::symlink(&outside, root.at.join("mirror")).expect("the link is made");
    std::os::unix::fs::symlink(outside.join("0.md"), root.at.join("notes/alias.md"))
        .expect("the link is made");
    let output = init_output(&root, &[]);
    assert_eq!(proposed_root(&root), "notes");
    assert!(
        output.contains("corpus root notes (2 Markdown files)"),
        "{output}"
    );
    assert!(output.contains("also found: other (1)\n"), "{output}");
}

/// `--corpus` names the root, so nothing was weighed and nothing is printed
/// beside it.
#[test]
fn a_named_corpus_prints_no_runners_up() {
    let root = tree("named-corpus", &[("docs", 2), ("packages", 5)]);
    let output = init_output(&root, &["--corpus", "packages"]);
    assert_eq!(proposed_root(&root), "packages");
    assert!(
        output.contains("\n  corpus root packages\n  package "),
        "{output}"
    );
    assert!(!output.contains("also found"), "{output}");
}

/// #2528: the example exclusion is a path from the repository root, as the
/// census writes one. Under the corpus root `.` it is `vendor/**`, and a root
/// written `./docs/` gives the example that `docs` gives.
#[test]
fn the_example_exclusion_is_written_from_the_repository_root() {
    for (label, corpus, example) in [
        ("dot", ".", "vendor/**"),
        ("dot-slash", "./", "vendor/**"),
        ("plain", "docs", "docs/vendor/**"),
        ("spelled", "./docs/", "docs/vendor/**"),
    ] {
        let root = tree(&format!("example-{label}"), &[("docs", 2)]);
        init_output(&root, &["--corpus", corpus]);
        let declaration = std::fs::read_to_string(root.at.join(".headwater/taxonomy.yml"))
            .expect("the declaration reads");
        assert!(
            declaration.contains(&format!("\n  root: {corpus}\n")),
            "{label}: the root is kept as the adopter named it: {declaration}"
        );
        assert!(
            declaration.contains(&format!("\n  #   - path: {example}\n")),
            "{label}: {declaration}"
        );
    }
}

/// A git repository with one Markdown file of its own, one inside `.git/`, and
/// the maintained package installed, bound by the real `init --corpus` and
/// resolved. `harness` is the arguments of the harness step.
///
/// The file in `.git/` is there because the templates of git hold no Markdown,
/// and an editor or a hook manager can put some there.
fn bound_at(label: &str, corpus: &str, harness: &[&str]) -> Root {
    let root = tree(label, &[]);
    root.write("README.md", "# the only document of this repository\n");
    let git = Command::new("git")
        .args(["init", "-q"])
        .arg(&root.at)
        .output()
        .expect("git runs");
    assert!(git.status.success(), "git makes the repository");
    root.write(".git/description.md", "# not a document\n");

    let artifact = root.beside("artifact");
    let digest = publish_maintained_source_into(&artifact);
    let (code, stderr) = root.run(
        &["taxonomy", "vendor", "--expect", digest.as_str()],
        Some(&artifact),
    );
    assert_eq!(code, Some(0), "{label}: `vendor` installs:\n{stderr}");
    init_output(&root, &["--corpus", corpus]);
    init_output(&root, harness);
    let declaration = root.read(".headwater/taxonomy.yml");
    let named = declaration.replace("\n  # namespace: ACME\n", "\n  namespace: ACME\n");
    assert_ne!(named, declaration, "{label}: the namespace line is there");
    root.write(".headwater/taxonomy.yml", &named);
    let (code, stderr) = root.run(&["taxonomy", "resolve"], None);
    assert_eq!(code, Some(0), "{label}: the taxonomy resolves:\n{stderr}");
    root
}

/// The status and the standard output of `check --strict` over `root`.
fn strict_report(root: &Root) -> (Option<i32>, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(["check", "--strict", "--root"])
        .arg(&root.at)
        .output()
        .expect("the binary runs");
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
    )
}

/// The paths that the census of `report` prints as untyped.
fn untyped_rows(report: &str) -> Vec<&str> {
    let lines: Vec<&str> = report.lines().collect();
    lines
        .windows(2)
        .filter(|pair| pair[1].starts_with("    untyped: "))
        .map(|pair| pair[0].trim())
        .collect()
}

/// #2619: with the corpus root at the repository root, the census counts no
/// file of git, of an installed package or of the harness step as an untyped
/// document. The one untyped row is the repository's own file.
#[test]
fn a_corpus_at_the_repository_root_leaves_out_the_folders_that_tools_write() {
    let cases: [(&str, &[&str], &[&str]); 4] = [
        (
            "root-every-tool",
            &["--harness"],
            &[
                ".claude/skills/headwater-orient/SKILL.md",
                ".claude/agents/headwater-maintainer.md",
                ".agents/skills/headwater-orient/SKILL.md",
            ],
        ),
        (
            "root-claude-code",
            &["--harness", "--for", "claude-code"],
            &[
                ".claude/skills/headwater-orient/SKILL.md",
                ".claude/agents/headwater-maintainer.md",
            ],
        ),
        (
            "root-copilot-cli",
            &["--harness", "--for", "copilot-cli"],
            &[
                ".agents/skills/headwater-orient/SKILL.md",
                ".github/agents/headwater-maintainer.agent.md",
            ],
        ),
        (
            "root-codex",
            &["--harness", "--for", "codex"],
            &[".agents/skills/headwater-orient/SKILL.md"],
        ),
    ];
    for (label, harness, written) in cases {
        let root = bound_at(label, ".", harness);
        for path in written {
            assert!(root.at.join(path).is_file(), "{label}: no file at {path}");
        }
        let (code, stderr) = root.run(&["generate"], None);
        assert_eq!(code, Some(0), "{label}: `generate` runs:\n{stderr}");
        let (code, report) = strict_report(&root);
        assert_eq!(untyped_rows(&report), ["README.md"], "{label}:\n{report}");
        assert_eq!(code, Some(0), "{label}: the strict run passes:\n{report}");
    }
}

/// The exclusions stop at the folders that hold skills and agents. A whole
/// `.claude/**` would also hide a generated rule file that nothing claims.
#[test]
fn a_leftover_rule_file_is_still_found_at_the_repository_root() {
    let root = bound_at("root-leftover", ".", &["--harness"]);
    std::fs::create_dir_all(root.at.join(".claude/rules")).expect("the directory is made");
    root.write(
        ".claude/rules/left.md",
        "<!-- headwater:generated agent_rules. Placed by hand. -->\n\nA pointer.\n",
    );
    let (code, report) = strict_report(&root);
    assert_eq!(code, Some(1), "{report}");
    assert!(
        report.contains("generated.marker.unclaimed") && report.contains(".claude/rules/left.md"),
        "{report}"
    );
}

/// The part of the declaration from the comment on exclusions to the end.
fn exclusion_part(corpus: &str) -> String {
    let label = format!("exclusions-{}", corpus.replace(['.', '/'], "_"));
    let root = tree(&label, &[("docs", 1)]);
    init_output(&root, &["--corpus", corpus]);
    let declaration = root.read(".headwater/taxonomy.yml");
    let marker = "so the reason is not optional.\n";
    let at = declaration.find(marker).expect("the comment is there");
    declaration[at + marker.len()..].to_string()
}

/// Every spelling of the repository root gets the live list, and any other
/// root keeps the commented example alone.
#[test]
fn only_a_corpus_at_the_repository_root_gets_a_live_exclusion_list() {
    let dot = exclusion_part(".");
    assert!(dot.contains("\n  exclude:\n    - path: "), "{dot}");
    for spelled in ["./", "docs/.."] {
        assert_eq!(exclusion_part(spelled), dot, "{spelled}");
    }
    for other in ["docs", "./docs/"] {
        assert_eq!(
            exclusion_part(other),
            "  # exclude:\n  #   - path: docs/vendor/**\n  #     reason: vendored copies of \
             documents another team owns\n",
            "{other}"
        );
    }
}

/// A tree whose only Markdown is under a directory `init` skips is refused,
/// and the refusal names what was skipped rather than saying no Markdown is
/// there.
#[test]
fn a_tree_whose_markdown_is_all_skipped_is_refused_with_what_was_skipped() {
    let root = tree("all-skipped", &[("node_modules", 3), (".notes", 2)]);
    let (status, stderr) = root.run(&["init"], None);
    assert_eq!(status, Some(1), "{stderr}");
    assert!(
        stderr.contains(
            "apart from `node_modules`, `vendor` and a directory whose name starts with `.`"
        ),
        "{stderr}"
    );
    assert!(
        !root.at.join(".headwater/taxonomy.yml").exists(),
        "a refusal writes no declaration"
    );
}

/// `node_modules`, `vendor` and dot-directories are skipped at every depth, not
/// only at the top. A JavaScript monorepo with its dependencies installed has a
/// `node_modules` under each package, and each installed package carries a
/// README.md that would otherwise make `packages` win.
#[test]
fn installed_and_hidden_directories_are_skipped_at_every_depth() {
    let root = tree(
        "nested-skipped",
        &[
            ("guides", 3),
            ("packages/a/node_modules/x", 0),
            ("packages/a/vendor/y", 0),
            ("packages/a/.cache", 0),
        ],
    );
    std::fs::write(root.at.join("packages/a/README.md"), "# a\n").expect("the page writes");
    for page in 0..10 {
        for nested in ["node_modules/x", "vendor/y", ".cache"] {
            std::fs::write(
                root.at
                    .join(format!("packages/a/{nested}/README-{page}.md")),
                "# installed\n",
            )
            .expect("the page writes");
        }
    }
    let output = init_output(&root, &[]);
    assert_eq!(proposed_root(&root), "guides");
    assert!(output.contains("also found: packages (1)\n"), "{output}");
}

/// Only a file whose name ends `.md`, exact and in lower case, counts, because
/// that is the one test the census applies before it reads a file as a
/// document. Three `.mdx` files lose to one `.md`, and a `.MD` file counts for
/// nothing, so `init` never proposes a root that `check` reads as no
/// documents.
#[test]
fn only_a_lower_case_md_file_counts_as_markdown() {
    let root = tree("extension-md-only", &[("notes", 1)]);
    for (directory, file) in [
        ("site", "a.mdx"),
        ("site", "b.mdx"),
        ("site", "c.mdx"),
        ("pages", "a.markdown"),
        ("pages", "b.markdown"),
        ("upper", "A.MD"),
        ("upper", "B.MD"),
        ("upper", "C.Md"),
    ] {
        std::fs::create_dir_all(root.at.join(directory)).expect("the directory is made");
        std::fs::write(root.at.join(directory).join(file), "# a page\n").expect("the page writes");
    }
    let output = init_output(&root, &[]);
    assert_eq!(proposed_root(&root), "notes");
    assert!(
        output.contains("\n  corpus root notes\n"),
        "no other directory holds a counted file, so the root is printed alone:\n{output}"
    );
}

/// `vendor` writes the installed version over the placeholder `0.0.0`, and
/// over nothing else (#2391, HW-DR-0170).
///
/// Three declarations, each one held byte for byte: a version other than the
/// placeholder stands, a declaration that names another package is not
/// touched, and the placeholder becomes the installed version with no other
/// byte moved.
#[test]
fn vendor_writes_the_version_over_the_placeholder_alone() {
    let root = Root::over("vendor-version");
    let artifact = root.beside("artifact");
    let digest = publish_maintained_source_into(&artifact);
    let version = maintained_version();
    root.init();
    let written = root.read(".headwater/taxonomy.yml");
    let commented = written
        .lines()
        .find(|line| line.trim_start().starts_with("# digest:"))
        .expect("the declaration names the field `taxonomy vendor` reads")
        .to_string();
    let pinned = written.replace(&commented, &format!("  digest: {digest}"));

    for (label, declared, expected) in [
        (
            "the placeholder",
            pinned.clone(),
            pinned.replace("  version: 0.0.0\n", &format!("  version: {version}\n")),
        ),
        (
            "another version",
            pinned.replace("  version: 0.0.0\n", "  version: 1.2.3\n"),
            pinned.replace("  version: 0.0.0\n", "  version: 1.2.3\n"),
        ),
        (
            "another package",
            pinned.replace("package: headwater/standard", "package: acme/other"),
            pinned.replace("package: headwater/standard", "package: acme/other"),
        ),
    ] {
        root.write(".headwater/taxonomy.yml", &declared);
        let before = outside_the_packages(&root);
        let (code, stderr) = root.run(&["taxonomy", "vendor"], Some(&artifact));
        assert_eq!(code, Some(0), "{label}: `vendor` installs:\n{stderr}");
        assert_eq!(
            root.read(".headwater/taxonomy.yml"),
            expected,
            "{label}: `vendor` writes the version over `0.0.0` alone"
        );
        let mut after = outside_the_packages(&root);
        after.retain(|(path, _)| path != ".headwater/taxonomy.yml");
        let mut before = before;
        before.retain(|(path, _)| path != ".headwater/taxonomy.yml");
        assert_eq!(
            after, before,
            "{label}: every other file outside `.headwater/packages/` keeps its bytes"
        );
    }
}

/// Every file of the tree outside `.headwater/packages/`, with its bytes.
fn outside_the_packages(root: &Root) -> Vec<(String, Vec<u8>)> {
    let mut files = Vec::new();
    let mut pending = vec![root.at.clone()];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(&dir).expect("the directory reads") {
            let path = entry.expect("the entry reads").path();
            let relative = path
                .strip_prefix(&root.at)
                .expect("under the root")
                .to_string_lossy()
                .replace('\\', "/");
            if relative == ".headwater/packages" {
                continue;
            }
            if path.is_dir() {
                pending.push(path);
            } else {
                files.push((relative, std::fs::read(&path).expect("the file reads")));
            }
        }
    }
    files.sort();
    files
}

/// `vendor` before `init`: `init` finds the package, pins its version, and
/// says that nothing is pinned, with the `digest:` line to add.
#[test]
fn init_after_vendor_says_nothing_is_pinned_and_prints_the_line() {
    let root = Root::over("vendor-then-init");
    let artifact = root.beside("artifact");
    let digest = publish_maintained_source_into(&artifact);
    let (code, stderr) = root.run(
        &["taxonomy", "vendor", "--expect", digest.as_str()],
        Some(&artifact),
    );
    assert_eq!(code, Some(0), "`vendor` installs before `init`:\n{stderr}");

    let report = init_output(&root, &[]);
    assert!(
        report.contains("Nothing is pinned."),
        "`init` says that nothing is pinned:\n{report}"
    );
    assert!(
        report.contains(&format!("\n  digest: {digest}\n")),
        "`init` prints the line to add:\n{report}"
    );
    assert_eq!(
        pinned_digest(&root),
        None,
        "`init` writes no digest itself, because the value is the reader's to compare"
    );
    assert!(
        report
            .contains("  1. In `.headwater/taxonomy.yml`, add the line `  namespace: ACME` below")
            && report.contains("  2. headwater taxonomy resolve\n"),
        "the steps left are the namespace and the resolve:\n{report}"
    );
}

/// The two refusals a first run meets name what to write: the placeholder
/// version names `init` and the value, and a missing package names `vendor`.
#[test]
fn the_version_and_the_package_refusals_name_the_value_and_the_command() {
    let root = Root::over("first-run-refusals");
    root.init();
    let (code, stderr) = root.run(&["taxonomy", "resolve"], None);
    assert_eq!(code, Some(1), "no package is installed:\n{stderr}");
    assert!(
        stderr.contains(&headwater_resolve::first_run::vendor_command())
            && !stderr.contains("os error"),
        "the refusal names the `vendor` command, not an operating system error:\n{stderr}"
    );

    let artifact = root.beside("artifact");
    let digest = publish_maintained_source_into(&artifact);
    let (code, stderr) = root.run(
        &["taxonomy", "vendor", "--expect", digest.as_str()],
        Some(&artifact),
    );
    assert_eq!(code, Some(0), "`vendor` installs:\n{stderr}");
    let version = maintained_version();
    let declaration = root
        .read(".headwater/taxonomy.yml")
        .replace(&format!("  version: {version}\n"), "  version: 0.0.0\n");
    root.write(".headwater/taxonomy.yml", &declaration);
    let (code, stderr) = root.run(&["taxonomy", "resolve"], None);
    assert_eq!(code, Some(1), "the placeholder is refused:\n{stderr}");
    assert!(
        stderr.contains("`headwater init` wrote 0.0.0 as a placeholder")
            && stderr.contains(&format!("Write `version: {version}` under `taxonomy:`")),
        "the refusal says who wrote 0.0.0 and names the value to write:\n{stderr}"
    );
}

/// A declaration that names another release of the package the engine knows
/// gets no address and no digest from the engine (#2598). The zip of the known
/// release cannot match that version.
#[test]
fn a_resolve_over_another_release_does_not_print_the_release_the_engine_knows() {
    use headwater_resolve::first_run::{STANDARD_DIGEST, STANDARD_LOCATION, STANDARD_VERSION};
    let root = Root::over("first-run-another-release");
    root.init();
    let another = "5.12.0";
    assert_ne!(STANDARD_VERSION, another);
    let written = root.read(".headwater/taxonomy.yml");
    let declaration = written.replace("  version: 0.0.0\n", &format!("  version: {another}\n"));
    assert_ne!(written, declaration, "`init` wrote the placeholder");
    root.write(".headwater/taxonomy.yml", &declaration);
    let (code, stderr) = root.run(&["taxonomy", "resolve"], None);
    assert_eq!(code, Some(1), "no package is installed:\n{stderr}");
    assert!(
        stderr.contains("`headwater taxonomy vendor <location> --expect <digest>`"),
        "the refusal leaves both values to the publisher:\n{stderr}"
    );
    assert!(
        !stderr.contains(STANDARD_LOCATION) && !stderr.contains(STANDARD_DIGEST),
        "the refusal names the release that the engine knows:\n{stderr}"
    );
}

/// A fetch that fails names the directory form, which needs no network.
#[cfg(feature = "fetch")]
#[test]
fn a_failed_fetch_names_the_directory_form() {
    let root = Root::over("offline");
    root.init();
    let closed = std::net::TcpListener::bind("127.0.0.1:0").expect("a loopback port binds");
    let location = format!(
        "http://{}/headwater-standard.zip",
        closed.local_addr().expect("the port reads")
    );
    drop(closed);
    let (code, stderr) = root.run(
        &[
            "taxonomy",
            "vendor",
            location.as_str(),
            "--expect",
            "sha256:0000000000000000000000000000000000000000000000000000000000000000",
        ],
        None,
    );
    assert_eq!(code, Some(1), "the fetch fails:\n{stderr}");
    assert!(
        stderr.contains("With no network, get the zip another way, unpack it outside this")
            && stderr.contains("give `vendor` the directory in place of the address"),
        "the failure names the directory form:\n{stderr}"
    );
}
