// SPDX-License-Identifier: Apache-2.0
//! The corpus namespace that `.headwater/taxonomy.yml` states, and the
//! top-level `x-` keys of that file, which belong to the adopter (#2579).
//!
//! # The defect this file exists for
//!
//! A repository that takes a flattened package from its organization has
//! nothing of its own to declare but a prefix. It wrote an overlay file for
//! that one line, because the overlay was the only place that could carry the
//! corpus namespace. An adopter also keeps settings of their own tools beside
//! the declaration, and nothing said which keys a later engine leaves alone.
//!
//! # Why these cases drive the binary
//!
//! Each claim is about a sequence of commands: what `resolve` writes, what
//! `check --strict` then makes of an edit that nobody resolved, and what a
//! report says. The merge itself is held by `corpus_namespace.rs` in the
//! resolver crate.
//!
//! # The settings of a wrong shape
//!
//! The last cases are about four other keys of the same file (#2730). A list
//! under `taxonomy.digest`, or one name under `taxonomy.bundles`, was read as
//! no value, and every command exited 0. So a pin stopped holding its package
//! with no message. Each case writes the shape and drives the three verbs.

use std::path::{Path, PathBuf};
use std::process::Command;

pub(crate) const DECLARATION: &str = ".headwater/taxonomy.yml";
pub(crate) const OVERLAY: &str = ".headwater/overlay.yml";
pub(crate) const LOCK: &str = ".headwater/taxonomy.lock";
pub(crate) const STANDARD: &str = ".headwater/packages/headwater-standard";

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// A scratch corpus that removes itself, named for the case that made it.
pub(crate) struct Corpus(pub(crate) PathBuf);

impl Drop for Corpus {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub(crate) struct Ran {
    pub(crate) code: Option<i32>,
    pub(crate) out: String,
    pub(crate) err: String,
}

impl Ran {
    /// Both streams, each run of whitespace folded to one space, so a sentence
    /// reads as one wherever a report wrapped it.
    pub(crate) fn flat(&self) -> String {
        format!("{} {}", self.out, self.err)
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }
}

impl Corpus {
    /// An empty scratch directory.
    pub(crate) fn scratch(label: &str) -> Corpus {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-declared-namespace-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the scratch tree is made");
        Corpus(at)
    }

    /// A corpus of one page that takes the vendored `headwater/standard`.
    ///
    /// `declared` is the text after `namespace: ` in the `corpus:` block, and
    /// `overlay` is the text of the overlay file. With no overlay, the
    /// declaration has no `overlay:` line and the file is not there.
    pub(crate) fn new(label: &str, declared: Option<&str>, overlay: Option<&str>) -> Corpus {
        let corpus = Corpus::scratch(label);
        copy(&repository().join(STANDARD), &corpus.0.join(STANDARD));
        corpus.write("docs/a.md", "# A page\n\nOne page of prose.\n");
        if let Some(text) = overlay {
            corpus.write(OVERLAY, text);
        }
        corpus.declare(declared, overlay.is_some());
        corpus
    }

    pub(crate) fn declare(&self, declared: Option<&str>, overlay: bool) {
        let manifest = self.read(&format!("{STANDARD}/package.yml"));
        let version = manifest
            .lines()
            .find_map(|line| line.strip_prefix("version: "))
            .expect("the manifest declares a version");
        let overlay = match overlay {
            true => format!("  overlay: {OVERLAY}\n"),
            false => String::new(),
        };
        let namespace = declared.map_or(String::new(), |value| format!("  namespace: {value}\n"));
        self.write(
            DECLARATION,
            &format!(
                "taxonomy:\n  package: headwater/standard\n  version: {version}\n{overlay}\
                 corpus:\n  root: docs\n{namespace}"
            ),
        );
    }

    pub(crate) fn write(&self, path: &str, text: &str) {
        let to = self.0.join(path);
        std::fs::create_dir_all(to.parent().expect("it has a parent")).expect("the parent is made");
        std::fs::write(to, text).expect("the file writes");
    }

    pub(crate) fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.0.join(path)).expect("the file reads")
    }

    pub(crate) fn run(&self, arguments: &[&str]) -> Ran {
        let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
            .args(arguments)
            .arg("--root")
            .arg(&self.0)
            .output()
            .expect("the binary runs");
        Ran {
            code: output.status.code(),
            out: String::from_utf8_lossy(&output.stdout).into_owned(),
            err: String::from_utf8_lossy(&output.stderr).into_owned(),
        }
    }

    /// Run a command that has to exit 0.
    pub(crate) fn passes(&self, arguments: &[&str]) -> Ran {
        let ran = self.run(arguments);
        assert_eq!(
            ran.code,
            Some(0),
            "`headwater {}` exits 0:\n{}{}",
            arguments.join(" "),
            ran.out,
            ran.err
        );
        ran
    }

    /// `check --strict` fails on `taxonomy.lock.stale` at the declaration, and
    /// gives back the report.
    fn is_stale(&self) -> String {
        let ran = self.run(&["check", "--strict"]);
        let text = ran.flat();
        assert_eq!(ran.code, Some(1), "the strict check fails: {text}");
        assert!(
            text.contains("taxonomy.lock.stale")
                && text.contains("`.headwater/taxonomy.yml` no longer matches"),
            "the finding is on the declaration: {text}"
        );
        text
    }
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("the destination is made");
    for entry in std::fs::read_dir(from).expect("the source reads") {
        let entry = entry.expect("the entry reads").path();
        let target = to.join(entry.file_name().expect("it has a name"));
        match entry.is_dir() {
            true => copy(&entry, &target),
            false => {
                std::fs::copy(&entry, &target).expect("the file copies");
            }
        }
    }
}

/// **The decisive case.** The declaration states the namespace and there is no
/// overlay, so the corpus resolves and passes. The declaration is no source of
/// the lock, so an edit of the value that nobody resolved must still be found:
/// otherwise every check reads the old prefix and says nothing.
#[test]
fn a_declared_namespace_with_no_overlay_resolves_and_a_change_of_it_makes_the_lock_stale() {
    let corpus = Corpus::new("decisive", Some("ACME"), None);
    corpus.passes(&["taxonomy", "resolve"]);
    corpus.passes(&["taxonomy", "resolve", "--check"]);
    corpus.passes(&["taxonomy", "validate"]);
    corpus.passes(&["check", "--strict"]);

    corpus.declare(Some("BETA"), false);
    let text = corpus.is_stale();
    assert!(
        text.contains("`BETA`") && text.contains("`ACME`"),
        "the finding names both values: {text}"
    );

    corpus.passes(&["taxonomy", "resolve"]);
    corpus.passes(&["check", "--strict"]);

    // The case of the value counts, because each number is minted with it.
    corpus.declare(Some("beta"), false);
    let text = corpus.is_stale();
    assert!(
        text.contains("`BETA`") && text.contains("`beta`"),
        "the finding names both spellings: {text}"
    );
}

/// A value whose bare spelling YAML reads as something else than text: quoted,
/// it is a namespace in either file, and one taxonomy digest answers for both.
#[test]
fn a_quoted_value_resolves_to_one_digest_from_either_file() {
    for (at, value) in ["\"null\"", "\"~\"", "\"123\"", "\"A B\""]
        .iter()
        .enumerate()
    {
        let overlay = format!("namespace: {value}\nadd: {{}}\n");
        let digests = [
            Corpus::new(&format!("quoted-o{at}"), None, Some(&overlay)),
            Corpus::new(&format!("quoted-d{at}"), Some(value), None),
        ]
        .map(|corpus| {
            corpus.passes(&["taxonomy", "resolve"]);
            corpus.passes(&["check", "--strict"]);
            digest_of(&corpus.read(LOCK)).to_string()
        });
        assert_eq!(digests[0], digests[1], "{value}");
    }
}

/// The lock record is compared in both directions: a namespace that the
/// declaration gained and one that it lost are each a stale lock, and a
/// resolve clears each.
#[test]
fn a_declared_namespace_that_was_added_or_removed_makes_the_lock_stale() {
    let corpus = Corpus::new("both-directions", None, Some("namespace: ACME\nadd: {}\n"));
    corpus.passes(&["taxonomy", "resolve"]);
    let plain = corpus.read(LOCK);
    assert!(!plain.contains("corpus_namespace"), "{plain}");
    corpus.passes(&["check", "--strict"]);

    corpus.declare(Some("ACME"), true);
    let text = corpus.is_stale();
    assert!(text.contains("the lock records none from it"), "{text}");
    corpus.passes(&["taxonomy", "resolve"]);
    corpus.passes(&["check", "--strict"]);
    let both = corpus.read(LOCK);
    assert!(both.contains("\ncorpus_namespace: \"ACME\"\n"), "{both}");
    assert_eq!(
        digest_of(&plain),
        digest_of(&both),
        "one taxonomy digest whichever file states the value"
    );

    corpus.declare(None, true);
    let text = corpus.is_stale();
    assert!(text.contains("states no corpus namespace"), "{text}");
    corpus.passes(&["taxonomy", "resolve"]);
    assert_eq!(corpus.read(LOCK), plain, "the lock is the first one again");
}

fn digest_of(lock: &str) -> &str {
    lock.lines()
        .find_map(|line| line.strip_prefix("  digest: "))
        .expect("the lock states its digest")
}

/// An overlay alone resolves to the lock it gave before the declaration could
/// state a namespace. The recorded file was written by the engine of commit
/// `a087c0f39`, before the first engine edit of #2579. `HEADWATER_BLESS=1`
/// records it again, for a change of the lock that is about something else.
#[test]
fn an_overlay_alone_writes_the_lock_it_wrote_before() {
    let corpus = Corpus::scratch("recorded");
    let package = ".headwater/packages/acme-small";
    corpus.write("docs/a.md", "# A page\n");
    corpus.write(
        &format!("{package}/package.yml"),
        "package: acme/fixture\nversion: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n",
    );
    corpus.write(
        &format!("{package}/taxonomy.yml"),
        include_str!("../../resolve/fixtures/validate/a-scheme-that-names-nobody/base.yml"),
    );
    corpus.write(
        DECLARATION,
        &format!(
            "taxonomy:\n  package: acme/fixture\n  version: 1.0.0\n  overlay: {OVERLAY}\ncorpus:\n  root: docs\n"
        ),
    );
    corpus.write(
        OVERLAY,
        "namespace: ACME\noverride:\n  identifier_schemes.answered_with_nothing_id.namespace: OWN\n  shelves.decisions.path: \"docs/{namespace_lower}/**\"\n",
    );
    corpus.passes(&["taxonomy", "resolve"]);
    let written = corpus.read(LOCK);
    let recorded = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/declared-namespace/overlay-alone.lock");
    if std::env::var_os("HEADWATER_BLESS").is_some() {
        std::fs::write(&recorded, &written).expect("the record writes");
    }
    let recorded = std::fs::read_to_string(&recorded)
        .expect("the record reads")
        .replace("\r\n", "\n");
    assert_eq!(written, recorded);
}

/// The declaration and the overlay state one value: accepted. Two values: each
/// verb that resolves refuses, names both values and both files, and no lock is
/// written.
#[test]
fn two_different_namespaces_are_refused_and_no_lock_is_written() {
    let corpus = Corpus::new("conflict", Some("ACME"), Some("namespace: ACME\nadd: {}\n"));
    let equal = corpus.passes(&["taxonomy", "resolve"]);
    assert!(!equal.flat().contains("corpus.namespace"), "{}", equal.err);
    let before = corpus.read(LOCK);

    corpus.declare(Some("BETA"), true);
    for verb in [
        &["taxonomy", "resolve"][..],
        &["taxonomy", "resolve", "--check"][..],
        &["taxonomy", "validate"][..],
    ] {
        let ran = corpus.run(verb);
        let text = ran.flat();
        assert_eq!(ran.code, Some(1), "{verb:?}: {text}");
        for named in ["`ACME`", "`BETA`", DECLARATION, OVERLAY] {
            assert!(
                text.contains(named),
                "{verb:?}: the refusal names {named}: {text}"
            );
        }
    }
    assert_eq!(corpus.read(LOCK), before, "the lock did not move");
    std::fs::remove_file(corpus.0.join(LOCK)).expect("the lock goes");
    corpus.run(&["taxonomy", "resolve"]);
    assert!(!corpus.0.join(LOCK).exists(), "no lock is written");
}

/// With an `overlay:` line, the file has to be there: a corpus whose overlay
/// was deleted would otherwise lose every override with no message. The refusal
/// names both ways out, and the second one works.
#[test]
fn a_named_overlay_that_is_gone_is_refused_with_both_remedies() {
    let corpus = Corpus::new("gone", Some("ACME"), Some("add: {}\n"));
    std::fs::remove_file(corpus.0.join(OVERLAY)).expect("the overlay goes");
    let ran = corpus.run(&["taxonomy", "resolve"]);
    let text = ran.flat();
    assert_eq!(ran.code, Some(1), "{text}");
    assert!(
        text.contains(
            "`taxonomy.overlay` names `.headwater/overlay.yml`, and that file is not there"
        ) && text.contains("Restore the file, or remove the `overlay:` line"),
        "{text}"
    );
    corpus.declare(Some("ACME"), false);
    corpus.passes(&["taxonomy", "resolve"]);
}

/// The declaration passes no meta-schema, so its reader refuses each value that
/// is not one prefix, by the name of the key.
#[test]
fn a_declared_namespace_that_is_not_one_value_is_refused_by_name() {
    for (label, value, why) in [
        ("empty", "\"\"", "names nobody"),
        ("bare", "", "is missing"),
        ("null", "null", "is missing"),
        ("tilde", "~", "is missing"),
        ("list", "[ACME]", "is a list or a mapping"),
        ("mapping", "{prefix: ACME}", "is a list or a mapping"),
    ] {
        let corpus = Corpus::new(&format!("value-{label}"), Some(value), None);
        let ran = corpus.run(&["taxonomy", "resolve"]);
        let text = ran.flat();
        assert_eq!(ran.code, Some(1), "{label}: {text}");
        assert!(
            text.contains("`corpus.namespace` is one value") && text.contains(why),
            "{label}: {text}"
        );
    }
}

/// A declaration of four settings, each one line or more that a case replaces.
///
/// The bundles are a pair that resolves together, so a refusal here is about
/// the shape of a value and never about what a bundle needs.
struct Settings<'a> {
    bundles: &'a str,
    digest: &'a str,
    overlay: &'a str,
    exclude: &'a str,
}

const SOUND: Settings<'static> = Settings {
    bundles: "  bundles: [design-spec, evidence-and-obligation]\n",
    digest: "",
    overlay: "  overlay: .headwater/overlay.yml\n",
    exclude: "  exclude:\n    - path: docs/old/**\n      reason: An archive.\n",
};

impl Corpus {
    /// Write a declaration that holds `settings`, over the package that is
    /// vendored here.
    fn settle(&self, settings: &Settings) {
        self.declare(Some("ACME"), false);
        let Settings {
            bundles,
            digest,
            overlay,
            exclude,
        } = settings;
        let text = self.read(DECLARATION).replacen(
            "corpus:\n",
            &format!("{bundles}{digest}{overlay}corpus:\n"),
            1,
        );
        self.write(DECLARATION, &format!("{text}{exclude}"));
    }

    /// The four sound settings, their overlay file, and the lock of them.
    fn settled(label: &str) -> Corpus {
        let corpus = Corpus::new(label, Some("ACME"), Some("namespace: ACME\n"));
        corpus.settle(&SOUND);
        corpus.passes(&["taxonomy", "resolve"]);
        corpus
    }
}

/// The digest that this repository pins its own vendored package at, read from
/// its declaration, because each release of the package moves it.
fn pinned() -> String {
    std::fs::read_to_string(repository().join(DECLARATION))
        .expect("this repository has a declaration")
        .lines()
        .find_map(|line| line.trim().strip_prefix("digest: "))
        .expect("this repository pins its package")
        .to_string()
}

/// A pin written as a list or as a mapping does not let a changed package pass.
///
/// The scalar form is the control: the same change fails on the pin there. Read
/// as no pin, the list exited 0 with no finding.
#[test]
fn a_changed_package_under_a_digest_of_a_wrong_shape_does_not_pass_the_strict_check() {
    let corpus = Corpus::settled("digest-shape");
    let digest = pinned();
    let scalar = format!("  digest: {digest}\n");
    corpus.settle(&Settings {
        digest: &scalar,
        ..SOUND
    });
    corpus.passes(&["taxonomy", "resolve"]);
    corpus.passes(&["check", "--strict"]);

    let page = format!("{STANDARD}/doctrine/starter.md");
    let changed = format!("{}\n", corpus.read(&page));
    corpus.write(&page, &changed);
    let ran = corpus.run(&["check", "--strict"]);
    assert_eq!(ran.code, Some(1), "{}", ran.flat());
    assert!(
        ran.flat().contains("taxonomy.pin.diverged"),
        "{}",
        ran.flat()
    );

    for written in [format!("[{digest}]"), format!("{{value: \"{digest}\"}}")] {
        let line = format!("  digest: {written}\n");
        corpus.settle(&Settings {
            digest: &line,
            ..SOUND
        });
        // A lock of the new declaration, wherever the engine writes one, so a
        // stale lock is never what fails the check below.
        corpus.run(&["taxonomy", "resolve"]);
        let ran = corpus.run(&["check", "--strict"]);
        let text = ran.flat();
        assert_eq!(ran.code, Some(1), "{written}: {text}");
        assert!(text.contains("`taxonomy.digest`"), "{written}: {text}");
        assert!(!text.contains(&digest), "no message repeats it: {text}");
    }
}

/// Each setting of a wrong shape is refused by the name of its key, by each
/// verb that reads the declaration, and the lock keeps its bytes.
#[test]
#[allow(clippy::too_many_lines)]
fn a_setting_of_a_wrong_shape_is_refused_by_name() {
    const OVERLAY_IS: &str = "`taxonomy.overlay` takes the path of one overlay file, as in `overlay: .headwater/overlay.yml`, or a mapping of overlay operations";
    const DIGEST_IS: &str = "`taxonomy.digest` takes one `sha256:` digest";
    const BUNDLES_ARE: &str = "`taxonomy.bundles` takes a list of bundle names";
    const EXCLUDE_IS: &str = "`corpus.exclude` takes a list of exclusions";
    let taxonomy = |bundles, digest, overlay| Settings {
        bundles,
        digest,
        overlay,
        ..SOUND
    };
    let bundles = |line| taxonomy(line, SOUND.digest, SOUND.overlay);
    let digest = |line| taxonomy(SOUND.bundles, line, SOUND.overlay);
    let overlay = |line| taxonomy(SOUND.bundles, SOUND.digest, line);
    let exclude = |line| Settings {
        exclude: line,
        ..SOUND
    };
    let rows = [
        (
            "overlay list",
            overlay("  overlay: [zq-value]\n"),
            OVERLAY_IS,
            "is a list",
        ),
        (
            "overlay empty list",
            overlay("  overlay: []\n"),
            OVERLAY_IS,
            "is a list",
        ),
        (
            "digest list",
            digest("  digest: [\"sha256:zq-value\"]\n"),
            DIGEST_IS,
            "is a list or a mapping",
        ),
        (
            "digest mapping",
            digest("  digest: {sha256: zq-value}\n"),
            DIGEST_IS,
            "is a list or a mapping",
        ),
        (
            "bundles one name",
            bundles("  bundles: zq-value\n"),
            BUNDLES_ARE,
            "is not a list",
        ),
        (
            "bundles mapping",
            bundles("  bundles: {zq-value: true}\n"),
            BUNDLES_ARE,
            "is not a list",
        ),
        (
            "bundles bare",
            bundles("  bundles:\n"),
            BUNDLES_ARE,
            "is missing",
        ),
        (
            "bundles item mapping",
            bundles("  bundles: [design-spec, evidence-and-obligation, {name: zq-value}]\n"),
            BUNDLES_ARE,
            "holds an item that is a list or a mapping",
        ),
        (
            "bundles item list",
            bundles("  bundles: [design-spec, evidence-and-obligation, [zq-value]]\n"),
            BUNDLES_ARE,
            "holds an item that is a list or a mapping",
        ),
        (
            "exclude one path",
            exclude("  exclude: zq-value/**\n"),
            EXCLUDE_IS,
            "is not a list",
        ),
        (
            "exclude mapping",
            exclude("  exclude: {path: zq-value/**, reason: An archive.}\n"),
            EXCLUDE_IS,
            "is not a list",
        ),
        (
            "exclude bare",
            exclude("  exclude:\n"),
            EXCLUDE_IS,
            "is missing",
        ),
        (
            "exclude entry with a bare reason",
            exclude("  exclude:\n    - path: zq-value/**\n      reason:\n"),
            "`corpus.exclude[0]`: an exclusion states a reason",
            "`reason` is missing, has no text",
        ),
        (
            "exclude entry with a bare path",
            exclude("  exclude:\n    - path:\n      reason: zq-value\n"),
            "`corpus.exclude[0]`: an exclusion names a path",
            "`path` is missing, has no text",
        ),
        (
            "exclude entry with an empty reason",
            exclude("  exclude:\n    - {path: zq-value/**, reason: \"\"}\n"),
            "`corpus.exclude[0]`: an exclusion states a reason",
            "`reason` is missing, has no text",
        ),
    ];

    let corpus = Corpus::settled("setting-shape");
    let lock = corpus.read(LOCK);
    let mut wrong = Vec::new();
    for (label, settings, is, why) in rows {
        corpus.settle(&settings);
        for verb in [
            &["taxonomy", "validate"][..],
            &["taxonomy", "resolve"],
            &["check"],
        ] {
            corpus.write(LOCK, &lock);
            let ran = corpus.run(verb);
            let text = ran.flat();
            if ran.code != Some(1)
                || !text.contains(is)
                || !text.contains(why)
                || text.contains("zq-value")
                || corpus.read(LOCK) != lock
            {
                wrong.push(format!(
                    "{label}, {}: {:?} {text}",
                    verb.join(" "),
                    ran.code
                ));
            }
        }
        std::fs::remove_file(corpus.0.join(LOCK)).expect("the lock goes");
        corpus.run(&["taxonomy", "resolve"]);
        if corpus.0.join(LOCK).exists() {
            wrong.push(format!("{label}: `resolve` wrote a lock"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// An empty list is a statement and not a defect: it takes no bundle and no
/// exclusion, as an absent key does, and the lock is the same.
#[test]
fn an_empty_list_of_bundles_or_exclusions_reads_as_the_absent_key() {
    let corpus = Corpus::settled("empty-list");
    let selected = corpus.read(LOCK);
    let absent = Settings {
        bundles: "",
        digest: "",
        overlay: "",
        exclude: "",
    };
    corpus.settle(&absent);
    corpus.passes(&["taxonomy", "resolve"]);
    let none = corpus.read(LOCK);
    assert_ne!(none, selected, "the two bundles reach the lock");
    corpus.settle(&Settings {
        bundles: "  bundles: []\n",
        exclude: "  exclude: []\n",
        ..absent
    });
    corpus.passes(&["taxonomy", "validate"]);
    corpus.passes(&["taxonomy", "resolve"]);
    corpus.passes(&["check", "--strict"]);
    assert_eq!(corpus.read(LOCK), none);
}

/// `new` mints under the declared prefix, and the document it wrote passes.
#[test]
fn a_document_is_minted_under_the_declared_namespace() {
    let corpus = Corpus::new("mint", Some("ACME"), None);
    corpus.passes(&["taxonomy", "resolve"]);
    let ran = corpus.passes(&["new", "decision", "--title", "One runner"]);
    assert!(ran.flat().contains("ACME-DR-0001"), "{}", ran.out);
}

/// A declaration with CRLF line endings and a byte order mark states the same
/// namespace, and the carriage return is no part of it.
#[test]
fn a_crlf_declaration_with_a_byte_order_mark_states_the_same_namespace() {
    let corpus = Corpus::new("crlf", Some("ACME"), None);
    corpus.passes(&["taxonomy", "resolve"]);
    let lock = corpus.read(LOCK);
    let text = corpus.read(DECLARATION).replace('\n', "\r\n");
    corpus.write(DECLARATION, &format!("\u{feff}{text}"));
    corpus.passes(&["check", "--strict"]);
    corpus.passes(&["taxonomy", "resolve"]);
    assert_eq!(corpus.read(LOCK), lock);
}

/// `taxonomy diff` and `taxonomy migrate` resolve a candidate of their own, and
/// each drops the error of that resolve. So a call that did not pass the
/// declared namespace would be silent. `diff` reads a shelf that writes
/// `{namespace_lower}`: a candidate that did not fill it is a moved base.
/// `migrate` reads a declaration that disagrees with the overlay: a candidate
/// that did not see the declaration would resolve.
#[test]
fn diff_and_migrate_resolve_the_candidate_under_the_declared_namespace() {
    let overlay = "override:\n  shelves.decisions.path: \"docs/{namespace_lower}/**\"\n";
    let corpus = Corpus::new("candidate", Some("ACME"), Some(overlay));
    corpus.passes(&["taxonomy", "resolve"]);
    assert!(corpus.read(LOCK).contains("docs/acme/**"));
    let artifact = Corpus::scratch("candidate-artifact");
    copy(&repository().join(STANDARD), &artifact.0);
    let from = artifact.0.to_str().expect("the path is UTF-8").to_string();
    let ran = corpus.run(&["taxonomy", "diff", &from, "--now", "2026-12-23"]);
    assert!(
        ran.out.contains("the base resolved to the same text"),
        "{}{}",
        ran.out,
        ran.err
    );

    // The shipped payload covers a step from 4 to 5, so this corpus takes the
    // same content at 4.9.9.
    let package = corpus.read(&format!("{STANDARD}/package.yml"));
    let version = package
        .lines()
        .find_map(|line| line.strip_prefix("version: "))
        .expect("the manifest declares a version")
        .to_string();
    for file in ["package.yml", "taxonomy.yml"] {
        let path = format!("{STANDARD}/{file}");
        let text = corpus.read(&path).replacen(
            &format!("\nversion: {version}\n"),
            "\nversion: 4.9.9\n",
            1,
        );
        corpus.write(&path, &text);
    }
    corpus.declare(Some("ACME"), true);
    corpus.passes(&["taxonomy", "resolve"]);
    let unresolved = "the candidate did not resolve under this repository's overlays";
    let agreed = corpus.run(&["taxonomy", "migrate", &from]);
    assert!(
        agreed.out.contains("4.9.9") && !agreed.flat().contains(unresolved),
        "{}{}",
        agreed.out,
        agreed.err
    );
    corpus.write(OVERLAY, &format!("namespace: BETA\n{overlay}"));
    let refused = corpus.run(&["taxonomy", "migrate", &from]);
    assert!(
        refused.flat().contains(unresolved),
        "{}{}",
        refused.out,
        refused.err
    );
}

/// The step that `check` prints before a lock is there asks for the namespace
/// where neither file states one, and for nothing where one does. A corpus with
/// no overlay gets the step too, and so does one whose overlay file is on disk
/// and is not named, because no resolve reads that file. A named overlay that
/// does not read gets no step, because the namespace may be in it, and the
/// resolve names what is wrong with it.
#[test]
fn the_namespace_step_is_printed_until_a_file_that_is_read_states_one() {
    // `flat` folds the two spaces that open the line.
    let step = "add the line ` namespace: ACME` below `corpus:`";
    let stated = Some("namespace: ACME\nadd: {}\n");
    for (label, declared, overlay, named, asks) in [
        ("neither", None, None, false, true),
        ("declared", Some("ACME"), None, false, false),
        ("overlay-silent", None, Some("add: {}\n"), true, true),
        ("overlay-states", None, stated, true, false),
        ("overlay-unnamed", None, stated, false, true),
        (
            "declared-and-silent",
            Some("ACME"),
            Some("add: {}\n"),
            true,
            false,
        ),
        (
            "overlay-unreadable",
            None,
            Some("namespace: [ACME\n"),
            true,
            false,
        ),
        ("overlay-no-mapping", None, Some("- add\n"), true, false),
    ] {
        let corpus = Corpus::new(&format!("step-{label}"), declared, overlay);
        corpus.declare(declared, named);
        let ran = corpus.run(&["check"]);
        assert_ne!(ran.code, Some(0), "{label}: no lock is there");
        assert_eq!(ran.flat().contains(step), asks, "{label}: {}", ran.flat());
    }
}

/// The vendored `headwater/standard`, published as an artifact: the corpus that
/// holds it, its directory and the digest that the publish printed.
fn published(label: &str) -> (Corpus, PathBuf, String) {
    let publisher = Corpus::new(label, None, None);
    std::fs::remove_file(publisher.0.join(STANDARD).join("release.yml"))
        .expect("the release record goes");
    let artifact = publisher.0.join("out");
    let report = publisher.passes(&[
        "taxonomy",
        "publish",
        "--out",
        artifact.to_str().expect("the path is UTF-8"),
    ]);
    let digest = report
        .out
        .lines()
        .find_map(|line| line.trim().strip_prefix("digest "))
        .expect("the publish prints a digest")
        .to_string();
    (publisher, artifact, digest)
}

/// The step that asks for a corpus namespace, as `flat` folds it.
const STEP: &str = "add the line ` namespace: ACME` below `corpus:`";

/// A declaration that selects two bundles, at `version`, with an overlay.
fn selecting(version: &str, bundles: &str) -> String {
    format!(
        "taxonomy:\n  package: headwater/standard\n  version: {version}\n  \
         # digest: sha256:<the digest the publisher printed>\n  bundles: [{bundles}]\n  \
         overlay: {OVERLAY}\ncorpus:\n  root: docs\n"
    )
}

/// Every scheme that `taxonomy resolve` refuses for want of a namespace, read
/// from the refusal, so that a release of the package moves no list here.
fn open_schemes(corpus: &Corpus) -> Vec<String> {
    let ran = corpus.run(&["taxonomy", "resolve"]);
    assert_ne!(ran.code, Some(0), "every scheme is open: {}", ran.flat());
    let schemes: std::collections::BTreeSet<String> = ran
        .flat()
        .split("`identifier_schemes.")
        .skip(1)
        .filter_map(|rest| rest.split_once(".namespace: <PREFIX>`"))
        .map(|(scheme, _)| scheme.to_string())
        .collect();
    schemes.into_iter().collect()
}

/// An overlay that gives each of `schemes` its own namespace.
fn answering(schemes: &[String]) -> String {
    let mut out = "add:\n".to_string();
    for scheme in schemes {
        out.push_str(&format!("  identifier_schemes.{scheme}.namespace: ACME\n"));
    }
    out
}

/// `vendor` asks for a corpus namespace where something in the merged taxonomy
/// waits for one, and not where the overlay answers every scheme (#2789).
///
/// The defect: the step read the two files for a corpus namespace and no scheme
/// at all, so a repository that gives each scheme its own prefix was told on
/// each `vendor` to add one that nothing would read.
#[test]
fn vendor_asks_for_a_namespace_only_where_something_waits_for_one() {
    const BUNDLES: &str = "brd-prd, standards-spec";
    const LOWER: &str = "override:\n  shelves.decisions.path: \"docs/{namespace_lower}/**\"\n";
    const LATER: &str = "override:\n  shelves.specifications.path: \"docs/{namespace_lower}/**\"\n";
    const LAYOUT: &str =
        "override:\n  shelves.decisions.layout: \"{namespace}-{seq:04d}-{slug}.md\"\n";
    let (_publisher, artifact, digest) = published("needless-source");
    let vendored = |label: &str, version: &str, overlay: &str| {
        let corpus = Corpus::scratch(&format!("needless-{label}"));
        corpus.write("docs/a.md", "# A page\n\nOne page of prose.\n");
        corpus.write(DECLARATION, &selecting(version, BUNDLES));
        corpus.write(OVERLAY, overlay);
        let ran = corpus.passes(&[
            "taxonomy",
            "vendor",
            artifact.to_str().expect("the path is UTF-8"),
            "--expect",
            &digest,
        ]);
        (corpus, ran.flat())
    };

    // Nothing is stated in any form.
    let (silent, report) = vendored("nothing", "0.0.0", "add: {}\n");
    assert!(report.contains(STEP), "nothing stated: {report}");
    let schemes = open_schemes(&silent);
    assert!(schemes.len() > 1, "the selection has schemes: {schemes:?}");
    let every = answering(&schemes);
    let empty = every.replacen("namespace: ACME", "namespace: \"\"", 1);

    for (label, version, overlay, asks) in [
        ("every", "0.0.0", every.clone(), false),
        // The package that `vendor` installs is not the declared version, as
        // on each upgrade, so the version step is there too.
        ("every-upgrade", "0.0.1", every.clone(), false),
        ("first-open", "0.0.0", answering(&schemes[1..]), true),
        (
            "last-open",
            "0.0.1",
            answering(&schemes[..schemes.len() - 1]),
            true,
        ),
        // The namespace of a scheme never fills a shelf.
        ("shelf-path", "0.0.0", format!("{every}{LOWER}"), true),
        ("shelf-layout", "0.0.0", format!("{every}{LAYOUT}"), true),
        // A shelf that a bundle brings, after the first one.
        ("later-shelf", "0.0.0", format!("{every}{LATER}"), true),
        // Stated, and refused by the resolve in its own words.
        ("empty", "0.0.0", empty, false),
    ] {
        let (corpus, report) = vendored(label, version, &overlay);
        assert_eq!(report.contains(STEP), asks, "{label}: {report}");
        assert_eq!(
            report.contains("version: 0.0.1"),
            version == "0.0.1",
            "{label}: the version step: {report}"
        );
        assert!(
            report.contains("headwater taxonomy resolve"),
            "{label}: the resolve is left: {report}"
        );
        // The advice and the resolve agree about what is missing.
        let declaration = corpus.read(DECLARATION);
        let installed = corpus.read(&format!("{STANDARD}/package.yml"));
        let installed = installed
            .lines()
            .find_map(|line| line.strip_prefix("version: "))
            .expect("the manifest declares a version")
            .to_string();
        corpus.write(
            DECLARATION,
            &declaration.replace("version: 0.0.1", &format!("version: {installed}")),
        );
        let resolved = corpus.run(&["taxonomy", "resolve"]);
        assert_eq!(
            resolved.code == Some(0),
            !asks && label != "empty",
            "{label}: {}",
            resolved.flat()
        );
    }
}

/// The steps that a report prints, each without its number.
fn steps(report: &str) -> Vec<String> {
    report
        .lines()
        .filter_map(|line| line.strip_prefix("  ")?.split_once(". "))
        .filter(|(number, _)| number.parse::<usize>().is_ok())
        .map(|(_, step)| step.to_string())
        .collect()
}

/// A pin that no artifact of these cases has.
fn old_pin() -> String {
    format!("sha256:{}", "a".repeat(64))
}

/// [`selecting`], with `pin` declared.
fn pinning(version: &str, pin: &str) -> String {
    selecting(version, "brd-prd, standards-spec").replace(
        "# digest: sha256:<the digest the publisher printed>",
        &format!("digest: {pin}"),
    )
}

/// An upgrade under a declared pin is the printed steps and nothing else: the
/// case makes each edit that a step states, with the values of that step, runs
/// each command, and ends in a `check` with no diverged pin (#2820).
///
/// The defect: `vendor --expect` said that the declared pin was left as it is,
/// and no step named the `digest:` line, so every later `check` reported the pin.
#[test]
fn the_steps_of_an_upgrade_under_a_pin_end_in_a_check_with_no_diverged_pin() {
    let (_publisher, artifact, digest) = published("upgrade-source");
    let corpus = Corpus::scratch("upgrade");
    corpus.write("docs/a.md", "# A page\n\nOne page of prose.\n");
    corpus.write(DECLARATION, &pinning("0.0.1", &old_pin()));
    corpus.write(OVERLAY, "namespace: ACME\nadd: {}\n");
    let report = corpus.passes(&[
        "taxonomy",
        "vendor",
        artifact.to_str().expect("the path is UTF-8"),
        "--expect",
        &digest,
    ]);

    let steps = steps(&report.out);
    let mut codes = Vec::new();
    for step in &steps {
        if let Some(command) = step.strip_prefix("headwater ") {
            let ran = corpus.run(&command.split(' ').collect::<Vec<_>>());
            codes.push((step.clone(), ran.code, ran.flat()));
            continue;
        }
        // The last quoted text of the edit is the line to write, and its key
        // says which line it takes the place of.
        let edit = step
            .strip_prefix(&format!("In `{DECLARATION}`, change "))
            .unwrap_or_else(|| panic!("an edit this case can make: {step}"));
        let line = edit
            .split_once(" to `")
            .and_then(|(_, rest)| rest.split_once('`'))
            .map(|(line, _)| line)
            .unwrap_or_else(|| panic!("the step states the line to write: {step}"));
        let key = line.split_once(": ").expect("a key and a value").0;
        let edited: String = corpus
            .read(DECLARATION)
            .lines()
            .map(
                |old| match old.trim_start().starts_with(&format!("{key}:")) {
                    true => format!("  {line}\n"),
                    false => format!("{old}\n"),
                },
            )
            .collect();
        corpus.write(DECLARATION, &edited);
    }

    let checked = corpus.run(&["check"]).flat();
    assert!(
        !checked.contains("taxonomy.pin.diverged"),
        "the steps {steps:#?}\nleave a diverged pin: {checked}"
    );
    assert!(!codes.is_empty(), "a command is left: {steps:#?}");
    for (command, code, text) in codes {
        assert_eq!(code, Some(0), "`{command}` exits 0: {text}");
    }
    corpus.passes(&["check", "--strict"]);
}

/// The digest step is there where the pin of the installed package differs,
/// after the version and before every other step, and nowhere else.
#[test]
fn vendor_names_the_digest_line_only_where_the_pin_of_that_package_differs() {
    let (_publisher, artifact, digest) = published("digest-step-source");
    let manifest = std::fs::read_to_string(artifact.join("package.yml")).expect("it reads");
    let installed = manifest
        .lines()
        .find_map(|line| line.strip_prefix("version: "))
        .expect("the manifest declares a version");
    const NAMED: &str = "namespace: ACME\nadd: {}\n";
    let other = pinning(installed, &old_pin()).replace("headwater/standard", "acme/other");
    let wanted = format!("`digest: {digest}`");

    for (label, declaration, overlay, expected) in [
        (
            "all",
            pinning("0.0.1", &old_pin()),
            "add: {}\n",
            &["`version: ", &wanted, "namespace: ACME", "resolve"][..],
        ),
        // The version agrees, and the pin alone is old.
        (
            "digest-alone",
            pinning(installed, &old_pin()),
            NAMED,
            &[&wanted, "resolve"][..],
        ),
        (
            "equal",
            pinning("0.0.1", &digest),
            NAMED,
            &["`version: ", "resolve"][..],
        ),
        // `vendor` writes the pin itself where none is declared.
        (
            "unpinned",
            selecting("0.0.1", "brd-prd, standards-spec"),
            NAMED,
            &["`version: ", "resolve"][..],
        ),
        // The pin belongs to the declared package, and another one came in.
        (
            "other-package",
            other,
            NAMED,
            &["taxonomy vendor", "resolve"][..],
        ),
    ] {
        let corpus = Corpus::scratch(&format!("digest-step-{label}"));
        corpus.write("docs/a.md", "# A page\n\nOne page of prose.\n");
        corpus.write(DECLARATION, &declaration);
        corpus.write(OVERLAY, overlay);
        let report = corpus.passes(&[
            "taxonomy",
            "vendor",
            artifact.to_str().expect("the path is UTF-8"),
            "--expect",
            &digest,
        ]);
        let steps = steps(&report.out);
        assert_eq!(steps.len(), expected.len(), "{label}: {}", report.out);
        for (step, part) in steps.iter().zip(expected) {
            assert!(step.contains(part), "{label}: `{part}` in {steps:#?}");
        }
    }
}

/// Where the schemes are not known, the step stays: the package is not
/// installed, or its sources do not merge under this declaration (#2789).
#[test]
fn the_namespace_step_stays_where_the_schemes_are_not_known() {
    let overlay = "add:\n  identifier_schemes.decision_id.namespace: ACME\n";
    let corpus = Corpus::new("schemes-unknown", None, Some(overlay));
    let known = corpus.run(&["check"]);
    assert!(!known.flat().contains(STEP), "{}", known.flat());

    let declaration = corpus.read(DECLARATION);
    corpus.write(
        DECLARATION,
        &declaration.replace("  overlay:", "  bundles: [no-such-bundle]\n  overlay:"),
    );
    let unmerged = corpus.run(&["check"]);
    assert!(unmerged.flat().contains(STEP), "{}", unmerged.flat());

    corpus.write(DECLARATION, &declaration);
    std::fs::remove_file(corpus.0.join(STANDARD).join("package.yml")).expect("the manifest goes");
    let absent = corpus.run(&["check"]);
    assert!(absent.flat().contains(STEP), "{}", absent.flat());
}

/// Every file under `at`, by relative path, with its bytes.
fn files(at: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    let mut out = std::collections::BTreeMap::new();
    let mut pending = vec![at.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(&dir).expect("the directory reads") {
            let path = entry.expect("the entry reads").path();
            if path.is_dir() {
                pending.push(path);
            } else {
                let name = path.strip_prefix(at).expect("under the root").to_path_buf();
                out.insert(name, std::fs::read(&path).expect("the file reads"));
            }
        }
    }
    out
}

/// HW-DR-0025: a publisher whose own declaration states a namespace publishes
/// the bytes that it publishes without one, as a plain package and as an
/// assembly. An assembly lists the schemes that it leaves to the adopter, so a
/// leaked value would show there first.
#[test]
fn a_publishers_own_namespace_reaches_no_artifact() {
    let mut published = Vec::new();
    for (label, declared) in [("stated", Some("ACME")), ("silent", None)] {
        let corpus = Corpus::new(&format!("publisher-{label}"), declared, None);
        // A maintained source carries no release record.
        std::fs::remove_file(corpus.0.join(STANDARD).join("release.yml"))
            .expect("the release record goes");
        let plain = corpus.0.join("out/plain");
        let assembly = corpus.0.join("out/assembly");
        corpus.passes(&[
            "taxonomy",
            "publish",
            "--out",
            plain.to_str().expect("the path is UTF-8"),
        ]);
        corpus.passes(&[
            "taxonomy",
            "publish",
            "--assembly",
            "starter",
            "--out",
            assembly.to_str().expect("the path is UTF-8"),
        ]);
        published.push((files(&plain), files(&assembly)));
    }
    assert!(!published[0].0.is_empty() && !published[0].1.is_empty());
    assert!(published[0] == published[1], "the artifacts are byte-equal");
}

// --- the adopter's own top-level keys ---------------------------------------

/// An `x-` block that writes the engine's own key names, each with a value that
/// the engine would act on or refuse if it read one.
const OWN_KEYS: &str = "\
x-acme:
  corpus: {root: nowhere, namespace: WRONG, roots: 3}
  engine: \">=9\"
  taxonomy: {package: acme/other, version: 9.9.9}
  imports: [1, two, null]
  harvests: {a: [b, {c: d}]}
  conformance: ~
  harness: {tools: [none]}
x-acme-text: |
  anything: [that: is, not YAML
x-: null
x-1: [1, 2]
";

/// **The contract of a top-level `x-` key**: the engine never reads its
/// content, warns about it or refuses it. The four verbs exit 0 and name it
/// nowhere, and what they write is byte-equal to what they write without it.
#[test]
fn a_top_level_x_key_is_read_by_nothing() {
    const VERBS: &[&[&str]] = &[
        &["taxonomy", "validate"],
        &["taxonomy", "resolve", "--check"],
        &["check", "--strict"],
        &["generate", "--check"],
    ];
    const DESCRIPTOR: &str = ".headwater/corpus.json";
    let corpus = Corpus::new("own-keys", Some("ACME"), None);
    corpus.passes(&["taxonomy", "resolve"]);
    corpus.passes(&["generate"]);
    let written = (corpus.read(LOCK), corpus.read(DESCRIPTOR));
    let silent: Vec<String> = VERBS.iter().map(|verb| corpus.passes(verb).out).collect();

    let declaration = corpus.read(DECLARATION);
    // Before the engine's keys and after them.
    for text in [
        format!("{OWN_KEYS}{declaration}"),
        format!("{declaration}{OWN_KEYS}"),
    ] {
        corpus.write(DECLARATION, &text);
        for (verb, before) in VERBS.iter().zip(&silent) {
            let ran = corpus.passes(verb);
            let report = ran.flat();
            assert!(
                !report.contains("x-") && !report.contains("acme/other"),
                "{verb:?} names the block: {report}"
            );
            if verb[0] == "taxonomy" {
                assert_eq!(&ran.out, before, "{verb:?} prints what it printed");
            }
        }
        corpus.passes(&["taxonomy", "resolve"]);
        corpus.passes(&["generate"]);
        assert_eq!(
            (corpus.read(LOCK), corpus.read(DESCRIPTOR)),
            written,
            "neither the lock nor the descriptor moves"
        );
    }
}

/// `vendor --expect` edits the declaration as text. A block scalar of an `x-`
/// key that holds the same two lines above the `taxonomy:` block stays as it is.
#[test]
fn vendor_edits_the_taxonomy_block_and_no_x_key() {
    let (_publisher, artifact, digest) = published("x-vendor-source");

    let corpus = Corpus::scratch("x-vendor");
    corpus.write("docs/a.md", "# A page\n\nOne page of prose.\n");
    corpus.passes(&["init"]);
    let block = "x-acme: |\n  taxonomy:\n    # digest: sha256:<the digest the publisher printed>\n    version: 0.0.0\n";
    let written = corpus.read(DECLARATION);
    corpus.write(DECLARATION, &format!("{block}{written}"));
    corpus.passes(&[
        "taxonomy",
        "vendor",
        artifact.to_str().expect("the path is UTF-8"),
        "--expect",
        &digest,
    ]);
    let after = corpus.read(DECLARATION);
    assert!(after.starts_with(block), "the block stands: {after}");
    let rest = &after[block.len()..];
    assert!(
        rest.contains(&format!("\n  digest: {digest}\n")) && !rest.contains("version: 0.0.0"),
        "the `taxonomy:` block holds both edits: {rest}"
    );
}
