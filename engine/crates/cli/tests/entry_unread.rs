// SPDX-License-Identifier: Apache-2.0
//! What `check --strict` makes of an entry under the corpus root that the
//! census could not read: a front-matter block that does not load, bytes that
//! are not text, a link that leads to no file in this repository, a named pipe
//! or a socket, a directory the walk could not read, and a corpus root that is
//! not there (#1737, the adopter's R23, HW-DR-0168).
//!
//! # The defect this target exists for
//!
//! Each of those entries was a census row and no finding, so a strict run
//! exited 0 over a corpus whose documents had not been read at all. The rule
//! `census.entry.unread` is an error, on for every corpus, one finding for
//! each row. `corpus.exclude` is the exit for an entry that is not a document,
//! and it now wins over a link, a pipe or a socket that it names. The second
//! half of [`the_core_corpus_fails_strict_and_passes_once_every_entry_is_excluded`]
//! is the case that catches an exclusion tested after the walk's own outcome.
//!
//! # Why these cases drive the binary
//!
//! The rule reads the census, and the census reads the disk. Only a run of the
//! binary proves that a link, a pipe and an unreadable directory reach the rule
//! with the class the remediation is chosen by, and that the cache key moves
//! when an entry breaks or is repaired. Each case assembles a scratch corpus
//! from the vendored package with no bundle.

use crate::common;

use std::path::PathBuf;

const RULE: &str = "census.entry.unread";

/// The version of headwater/standard this repository vendors, read from its
/// own consumer declaration, so the scratch corpus pins what is on disk.
fn vendored_version() -> String {
    let text = std::fs::read_to_string(common::repository().join(".headwater/taxonomy.yml"))
        .expect("the consumer declaration reads");
    text.lines()
        .map(str::trim)
        .find_map(|line| line.strip_prefix("version: "))
        .expect("the declaration pins a version")
        .to_string()
}

/// One decision on the decisions shelf, which raises nothing.
const TYPED: &str = "---\nid: ACME-DR-0001\ntitle: A decision that is typed\nstatus: \
    current\nstatus_since: 2026-08-01\nlast_verified: 2026-08-01\nsummary: One decision on a \
    shelf, which types it.\nprovenance:\n  warrant: asserted\n  agency: human\n  \
    evidence_basis: unevidenced\n---\n\n# A decision that is typed\n\n## Context\n\nA \
    fixture.\n\n## Decision\n\nIt is typed.\n\n## Consequences\n\nThe check reads it.\n";
const TYPED_PATH: &str = "docs/decisions/0001-a-decision-that-is-typed.md";

/// The adopter's three malformed forms, on a homogeneous shelf of their own.
const BAD_YAML: &str = "docs/governance/bad-yaml.md";
const SEQUENCE: &str = "docs/governance/sequence.md";
const UNCLOSED: &str = "docs/governance/unclosed.md";

/// The issue's own probe: a revision with no digest after the scheme.
const EMPTY_REVISION: &str = "docs/decisions/0002-empty-revision.md";

/// The governance shelf, which the adopter declares.
const GOVERNANCE: &str =
    "  shelves.governance:\n    title: Governance\n    path: docs/governance/**\n    \
     homogeneous: true\n    kind: decision\n";

/// A shelf that reads its documents' front matter from a `#` comment header
/// (HW-DR-0149).
const SCENARIOS: &str =
    "  shelves.scenarios:\n    title: Scenarios\n    path: docs/scenarios/**\n    \
     homogeneous: true\n    kind: decision\n    comment: hash\n";

struct Root {
    at: PathBuf,
}

impl Root {
    /// A corpus at `docs` with the typed decision and the governance shelf,
    /// `add` appended to the overlay's `add` block and `corpus` appended to
    /// the consumer declaration's `corpus` block.
    fn new(label: &str, add: &str, corpus: &str) -> Root {
        Root::under(common::scratch_base(), label, add, corpus, "docs")
    }

    fn under(base: PathBuf, label: &str, add: &str, corpus: &str, root: &str) -> Root {
        let at = base.join(format!("hw-eu-{}-{label}", std::process::id()));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the root is made");
        common::copy(
            &common::repository().join(".headwater/packages/headwater-standard"),
            &at.join(".headwater/packages/headwater-standard"),
        );
        let made = Root { at };
        made.write(
            ".headwater/taxonomy.yml",
            &format!(
                "taxonomy:\n  package: headwater/standard\n  version: {}\n  bundles: []\n  \
                 overlay: .headwater/overlay.yml\ncorpus:\n  root: {root}\n{corpus}",
                vendored_version()
            ),
        );
        made.write(
            ".headwater/overlay.yml",
            &format!("namespace: ACME\nadd:\n{GOVERNANCE}{add}"),
        );
        made.write(TYPED_PATH, TYPED);
        made.write(
            ".headwater/ids/decision_id/ACME-DR-0001",
            &format!("{TYPED_PATH}\n"),
        );
        let resolved = made.run(&["taxonomy", "resolve"]);
        assert_eq!(
            resolved.code,
            Some(0),
            "the scratch corpus resolves\n{resolved:?}"
        );
        made
    }

    fn write(&self, path: &str, text: &str) {
        let to = self.at.join(path);
        std::fs::create_dir_all(to.parent().expect("it has a parent"))
            .expect("the directory is there");
        std::fs::write(to, text).expect("the file writes");
    }

    /// One of the defects this target names, made at `path`.
    fn make(&self, defect: Defect, path: &str) {
        let to = self.at.join(path);
        std::fs::create_dir_all(to.parent().expect("it has a parent"))
            .expect("the directory is there");
        match defect {
            Defect::BadYaml => self.write(
                path,
                "---\nid: ACME-DR-0010\ntitle: [never closed\nstatus: current\n---\n\n# Bad\n",
            ),
            Defect::Sequence => self.write(path, "---\n- one\n- two\n---\n\n# A sequence\n"),
            Defect::Unclosed => self.write(
                path,
                "---\nid: ACME-DR-0012\ntitle: Never closed\n\n# Never closed\n",
            ),
            Defect::EmptyRevision => self.write(
                path,
                "---\nid: ACME-DR-0002\ntitle: An empty revision\nverified_revision: sha256:\n\
                 ---\n\n# An empty revision\n",
            ),
            Defect::ControlCharacter => self.write(
                path,
                "---\nid: ACME-DR-0013\ntitle: A n\u{0}ul\nstatus: current\n---\n\n# A NUL\n",
            ),
            Defect::NotText => {
                std::fs::write(&to, b"---\nid: \xff\xfe\n---\n").expect("the bytes write");
            }
            #[cfg(unix)]
            Defect::Dangling => {
                std::os::unix::fs::symlink("nowhere.md", &to).expect("the link is made");
            }
            #[cfg(unix)]
            Defect::Loop => {
                let name = to.file_name().expect("a name").to_owned();
                std::os::unix::fs::symlink(name, &to).expect("the link is made");
            }
            #[cfg(unix)]
            Defect::Pipe => {
                let made = std::process::Command::new("mkfifo")
                    .arg(&to)
                    .status()
                    .expect("mkfifo runs");
                assert!(made.success(), "the named pipe is made");
            }
            #[cfg(unix)]
            Defect::Socket => {
                drop(std::os::unix::net::UnixListener::bind(&to).expect("the socket is bound"));
            }
        }
    }

    fn run(&self, arguments: &[&str]) -> Ran {
        let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_headwater"));
        common::fence(&mut command, &self.at);
        let output = command
            .args(arguments)
            .arg("--root")
            .arg(&self.at)
            .output()
            .expect("the binary runs");
        Ran {
            code: output.status.code(),
            out: String::from_utf8_lossy(&output.stdout).into_owned(),
            err: String::from_utf8_lossy(&output.stderr).into_owned(),
        }
    }

    /// `check --strict`, as text and then as JSON, with the exit status of
    /// each held equal.
    fn strict(&self) -> (Ran, Vec<Json>) {
        let text = self.run(&["check", "--strict"]);
        let json = self.run(&["check", "--strict", "--format", "json"]);
        assert_eq!(text.code, json.code, "{text:?}\n{json:?}");
        (text, of_json(&json.out))
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        // A directory this test made unreadable is made readable again, or
        // the removal stops at it.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let locked = self.at.join("docs/locked");
            if locked.exists() {
                let _ = std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755));
            }
        }
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

#[derive(Clone, Copy, Debug)]
enum Defect {
    BadYaml,
    Sequence,
    Unclosed,
    EmptyRevision,
    ControlCharacter,
    NotText,
    #[cfg(unix)]
    Dangling,
    #[cfg(unix)]
    Loop,
    #[cfg(unix)]
    Pipe,
    #[cfg(unix)]
    Socket,
}

/// The two streams held apart.
#[derive(Debug)]
struct Ran {
    code: Option<i32>,
    out: String,
    err: String,
}

/// One finding of the text report: the `<path>[:<line>:<column>]` it is at,
/// and its rule, message and remedy with white space made one space.
#[derive(Debug)]
struct Text {
    at: String,
    body: String,
}

impl Ran {
    /// Each finding of `rule` in a text report. `Finding::render` writes the
    /// location and severity on one line and the rule on the next.
    fn of(&self, rule: &str) -> Vec<Text> {
        let lines: Vec<&str> = self.out.lines().collect();
        let mut found = Vec::new();
        for (at, pair) in lines.windows(2).enumerate() {
            let next = pair[1].trim_start();
            if !(next.starts_with(&format!("{rule} (")) || next.starts_with(&format!("{rule}: "))) {
                continue;
            }
            let mut body = String::new();
            for line in &lines[at + 1..] {
                if !line.starts_with("    ") {
                    break;
                }
                body.push_str(line);
                body.push(' ');
            }
            found.push(Text {
                at: pair[0].trim().to_string(),
                body: flat(&body),
            });
        }
        found
    }
}

/// One finding of `RULE` in a JSON report.
#[derive(Debug)]
struct Json {
    path: String,
    severity: String,
    line: String,
    column: String,
    message: String,
    remediation: String,
}

fn of_json(report: &str) -> Vec<Json> {
    let parsed = headwater_yaml::load(report).expect("the report parses");
    member(&parsed.value, "findings")
        .and_then(headwater_yaml::Value::as_seq)
        .expect("the report carries findings")
        .iter()
        .filter(|finding| text(member(&finding.value, "rule")) == RULE)
        .map(|finding| Json {
            path: text(member(&finding.value, "path")),
            severity: text(member(&finding.value, "severity")),
            line: text(member(&finding.value, "line")),
            column: text(member(&finding.value, "column")),
            message: text(member(&finding.value, "message")),
            remediation: text(member(&finding.value, "remediation")),
        })
        .collect()
}

fn member<'a>(value: &'a headwater_yaml::Value, key: &str) -> Option<&'a headwater_yaml::Value> {
    value
        .as_map()
        .and_then(|map| map.get(key))
        .map(|spanned| &spanned.value)
}

fn text(value: Option<&headwater_yaml::Value>) -> String {
    value
        .and_then(headwater_yaml::Value::as_scalar)
        .map(headwater_yaml::core_schema::as_str)
        .expect("a scalar")
        .to_string()
}

/// `text` with every run of white space made one space, because the report
/// wraps a finding across lines wherever its width falls.
fn flat(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The `corpus.exclude` entries that name each of `paths`.
fn excluding(paths: &[&str]) -> String {
    let mut block = "  exclude:\n".to_string();
    for path in paths {
        block.push_str(&format!(
            "    - path: {path}\n      reason: not a document of this corpus\n"
        ));
    }
    block
}

/// What one defect is expected to say: where, and a fragment of the reason.
struct Expected {
    path: &'static str,
    at: &'static str,
    reason: &'static str,
}

/// Hold both reports to `expected`: one error of the rule for each entry, at
/// its position, with its reason in the message, and nothing else of the rule.
fn holds(text: &Ran, json: &[Json], expected: &[Expected]) {
    let found = text.of(RULE);
    let mut paths: Vec<&str> = found
        .iter()
        .map(|finding| finding.at.split([':', ' ']).next().unwrap_or(""))
        .collect();
    paths.sort_unstable();
    let mut want: Vec<&str> = expected.iter().map(|e| e.path).collect();
    want.sort_unstable();
    assert_eq!(
        paths, want,
        "one finding for each entry\n{}{}",
        text.out, text.err
    );
    assert_eq!(json.len(), expected.len(), "{json:#?}");
    for entry in expected {
        // A position of 1:1 is written out, so a bare path reads as one.
        let at = match entry.at.contains(':') {
            true => entry.at.to_string(),
            false => format!("{}:1:1", entry.at),
        };
        let shown = found
            .iter()
            .find(|finding| finding.at.starts_with(&format!("{at} ")))
            .unwrap_or_else(|| panic!("no text finding at {}: {found:#?}", entry.at));
        assert!(shown.at.ends_with("✗ error"), "{shown:?}");
        assert!(
            shown.body.contains(entry.reason),
            "the text finding at {} carries `{}`: {shown:?}",
            entry.at,
            entry.reason
        );
        let listed = json
            .iter()
            .find(|finding| finding.path == entry.path)
            .unwrap_or_else(|| panic!("no JSON finding for {}: {json:#?}", entry.path));
        assert_eq!(listed.severity, "error", "{listed:?}");
        assert_eq!(
            format!("{}:{}:{}", listed.path, listed.line, listed.column),
            at,
            "{listed:?}"
        );
        assert!(listed.message.contains(entry.reason), "{listed:?}");
        assert!(!listed.remediation.is_empty(), "{listed:?}");
    }
}

/// The adopter's three forms, as the reports state each one.
fn governance() -> [(Defect, Expected); 3] {
    [
        (
            Defect::BadYaml,
            Expected {
                path: BAD_YAML,
                at: "docs/governance/bad-yaml.md:4:7",
                reason: "illegal placement of ':' indicator",
            },
        ),
        (
            Defect::Sequence,
            Expected {
                path: SEQUENCE,
                at: "docs/governance/sequence.md:2:1",
                reason: "front matter is a sequence",
            },
        ),
        (
            Defect::Unclosed,
            Expected {
                path: UNCLOSED,
                at: "docs/governance/unclosed.md:1:1",
                reason: "never closed",
            },
        ),
    ]
}

/// The decisive case. A header that does not load, an empty revision, a
/// sequence, a block never closed, a dangling link, a looping link and a named
/// pipe each fail a strict run with one error that names the path and the
/// reason, in the text report and in the JSON one. The same tree with every
/// one of them under `corpus.exclude` passes: before the exclusion was tested
/// ahead of the walk's own outcome, the link and the pipe stayed `unwalkable`.
#[cfg(unix)]
#[test]
fn the_core_corpus_fails_strict_and_passes_once_every_entry_is_excluded() {
    let defects: [(Defect, Expected); 7] = {
        let [bad, sequence, unclosed] = governance();
        [
            bad,
            sequence,
            unclosed,
            (
                Defect::EmptyRevision,
                Expected {
                    path: EMPTY_REVISION,
                    at: "docs/decisions/0002-empty-revision.md:4:",
                    reason: "is not read",
                },
            ),
            (
                Defect::Dangling,
                Expected {
                    path: "docs/dangling.md",
                    at: "docs/dangling.md",
                    reason: "leads to no file in this repository",
                },
            ),
            (
                Defect::Loop,
                Expected {
                    path: "docs/loop.md",
                    at: "docs/loop.md",
                    reason: "leads to no file in this repository",
                },
            ),
            (
                Defect::Pipe,
                Expected {
                    path: "docs/pipe.md",
                    at: "docs/pipe.md",
                    reason: "a named pipe, a socket or a device",
                },
            ),
        ]
    };
    let paths: Vec<&str> = defects.iter().map(|(_, e)| e.path).collect();
    for (label, corpus) in [
        ("core", String::new()),
        ("core-excluded", excluding(&paths)),
    ] {
        let root = Root::new(label, "", &corpus);
        for (defect, expected) in &defects {
            root.make(*defect, expected.path);
        }
        let (text, json) = root.strict();
        match corpus.is_empty() {
            true => {
                assert_eq!(text.code, Some(1), "{text:?}");
                // The empty revision's column is the loader's to state, so
                // the case reads it off the report rather than pinning it.
                let column = json
                    .iter()
                    .find(|finding| finding.path == EMPTY_REVISION)
                    .map(|finding| finding.column.clone())
                    .unwrap_or_default();
                let at = format!("docs/decisions/0002-empty-revision.md:4:{column}");
                let expected: Vec<Expected> = defects
                    .iter()
                    .map(|(_, e)| Expected {
                        path: e.path,
                        at: match e.path == EMPTY_REVISION {
                            true => Box::leak(at.clone().into_boxed_str()),
                            false => e.at,
                        },
                        reason: e.reason,
                    })
                    .collect();
                holds(&text, &json, &expected);
            }
            false => {
                assert!(text.of(RULE).is_empty(), "{}", text.out);
                assert!(json.is_empty(), "{json:#?}");
                assert_eq!(text.code, Some(0), "{text:?}");
            }
        }
    }
}

/// The adopter's corpus: three malformed files on a homogeneous shelf. Each
/// alone, then the three together, fails a strict run with one error each that
/// names the path, the position and the parse reason, in text and in JSON.
/// Each under `corpus.exclude` raises nothing and passes.
#[test]
fn the_adopters_three_malformed_files_each_fail_strict_alone_and_together() {
    let forms = governance();
    for (index, (defect, expected)) in forms.iter().enumerate() {
        let root = Root::new(&format!("governance-{index}"), "", "");
        root.make(*defect, expected.path);
        let (text, json) = root.strict();
        assert_eq!(text.code, Some(1), "{text:?}");
        holds(
            &text,
            &json,
            &[Expected {
                path: expected.path,
                at: expected.at,
                reason: expected.reason,
            }],
        );

        let excluded = Root::new(
            &format!("governance-{index}-excluded"),
            "",
            &excluding(&[expected.path]),
        );
        excluded.make(*defect, expected.path);
        let (text, json) = excluded.strict();
        assert!(text.of(RULE).is_empty(), "{}", text.out);
        assert!(json.is_empty(), "{json:#?}");
        assert_eq!(text.code, Some(0), "{text:?}");
    }

    let root = Root::new("governance-all", "", "");
    for (defect, expected) in &forms {
        root.make(*defect, expected.path);
    }
    let (text, json) = root.strict();
    assert_eq!(text.code, Some(1), "{text:?}");
    let expected: Vec<Expected> = forms
        .iter()
        .map(|(_, e)| Expected {
            path: e.path,
            at: e.at,
            reason: e.reason,
        })
        .collect();
    holds(&text, &json, &expected);
}

/// Each remaining defect alone, so that one finding cannot carry another.
#[cfg(unix)]
#[test]
fn each_other_defect_alone_is_one_error() {
    for (label, defect, path, reason) in [
        (
            "not-text",
            Defect::NotText,
            "docs/decisions/0003-not-text.md",
            "not UTF-8",
        ),
        (
            "dangling",
            Defect::Dangling,
            "docs/dangling.md",
            "leads to no file",
        ),
        ("loop", Defect::Loop, "docs/loop.md", "leads to no file"),
        ("pipe", Defect::Pipe, "docs/pipe.md", "a named pipe"),
    ] {
        let root = Root::new(label, "", "");
        root.make(defect, path);
        let (text, json) = root.strict();
        assert_eq!(text.code, Some(1), "{label}: {text:?}");
        holds(
            &text,
            &json,
            &[Expected {
                path,
                at: path,
                reason,
            }],
        );
    }
}

/// A raw NUL in a plain value of the front matter (#1737, R34 form 2). The
/// parser ended the stream at it, so the file read as typed with `status`
/// lost, and the run named a missing facet with no word about the NUL. Now
/// the loader refuses the character where it stands: one error of this rule
/// at line 3, column 11, naming U+0000, no `facet.required.missing` for the
/// file, and nothing at the typed control document.
#[test]
fn a_nul_in_a_plain_value_is_one_error_at_its_position_and_no_missing_facet() {
    const NUL: &str = "docs/decisions/0013-a-nul.md";
    let root = Root::new("nul", "", "");
    root.make(Defect::ControlCharacter, NUL);
    let (text, json) = root.strict();
    assert_eq!(text.code, Some(1), "{text:?}");
    holds(
        &text,
        &json,
        &[Expected {
            path: NUL,
            at: "docs/decisions/0013-a-nul.md:3:11",
            reason: "U+0000 is a character that YAML 1.2 does not admit in a stream",
        }],
    );
    assert!(
        text.of("facet.required.missing").is_empty(),
        "a file that does not load owes no facet\n{}",
        text.out
    );
    assert!(
        !text.out.contains(&format!("{TYPED_PATH}:")),
        "the typed control document raises nothing\n{}",
        text.out
    );
}

/// The base of a scratch tree that binds a socket. A socket path holds at
/// most 103 bytes on macOS and 107 on Linux, and a runner's `TMPDIR` can be
/// longer than that by itself, on `governed_pipe.rs`'s terms (#2164).
#[cfg(unix)]
fn socket_base(room: usize) -> PathBuf {
    let tmp = std::env::temp_dir();
    if tmp.as_os_str().len() + room <= 103 {
        tmp
    } else {
        PathBuf::from("/tmp")
    }
}

/// A socket is `Unwalkable::Special`, as a named pipe is. A character device
/// takes the same arm of `walk::EntryKind`, and making one needs root, so no
/// case makes it.
#[cfg(unix)]
#[test]
fn a_socket_is_one_error_and_an_excluded_one_is_none() {
    for (label, corpus) in [
        ("sock", String::new()),
        ("sock-x", excluding(&["docs/s.md"])),
    ] {
        let root = Root::under(socket_base(40), label, "", &corpus, "docs");
        root.make(Defect::Socket, "docs/s.md");
        let (text, json) = root.strict();
        match corpus.is_empty() {
            true => {
                assert_eq!(text.code, Some(1), "{text:?}");
                holds(
                    &text,
                    &json,
                    &[Expected {
                        path: "docs/s.md",
                        at: "docs/s.md",
                        reason: "a named pipe, a socket or a device",
                    }],
                );
                assert!(json[0]
                    .remediation
                    .contains("move it out of the corpus root"));
            }
            false => {
                assert!(json.is_empty(), "{json:#?}");
                assert_eq!(text.code, Some(0), "{text:?}");
            }
        }
    }
}

/// A live link to a file and a live link to a directory, each inside the
/// repository, give no finding: the file at the end is in the repository under
/// its own path. A link to a file outside the repository gives one, because no
/// clone carries that file.
#[cfg(unix)]
#[test]
fn a_live_link_inside_the_repository_passes_and_one_that_leads_out_fails() {
    let root = Root::new("links", "", "");
    std::os::unix::fs::symlink(
        "decisions/0001-a-decision-that-is-typed.md",
        root.at.join("docs/live.md"),
    )
    .expect("the file link is made");
    std::os::unix::fs::symlink("decisions", root.at.join("docs/alias"))
        .expect("the directory link is made");
    std::os::unix::fs::symlink(
        "../.headwater/taxonomy.yml",
        root.at.join("docs/declaration.md"),
    )
    .expect("the link out of the corpus root is made");
    let (text, json) = root.strict();
    assert!(text.of(RULE).is_empty(), "{}", text.out);
    assert!(json.is_empty(), "{json:#?}");
    assert_eq!(text.code, Some(0), "{text:?}");

    let outside = root
        .at
        .parent()
        .expect("a parent")
        .join(format!("hw-eu-{}-outside.md", std::process::id()));
    std::fs::write(&outside, "# Outside\n").expect("the outside file writes");
    std::os::unix::fs::symlink(&outside, root.at.join("docs/out.md"))
        .expect("the link out of the repository is made");
    let (text, json) = root.strict();
    let _ = std::fs::remove_file(&outside);
    assert_eq!(text.code, Some(1), "{text:?}");
    holds(
        &text,
        &json,
        &[Expected {
            path: "docs/out.md",
            at: "docs/out.md",
            reason: "leads to no file in this repository",
        }],
    );
}

/// A corpus root that is not there is one finding at the root's path, and the
/// remediation names `corpus.root`. An exclusion cannot cover it.
#[test]
fn a_missing_corpus_root_is_one_error() {
    let root = Root::under(
        common::scratch_base(),
        "missing-root",
        "",
        &excluding(&["docs/missing/**"]),
        "docs/missing",
    );
    let (text, json) = root.strict();
    assert_eq!(text.code, Some(1), "{text:?}");
    holds(
        &text,
        &json,
        &[Expected {
            path: "docs/missing",
            at: "docs/missing",
            reason: "the corpus root is not a directory",
        }],
    );
    assert!(json[0].remediation.contains("corpus.root"), "{json:#?}");
    assert!(!json[0].remediation.contains("corpus.exclude"), "{json:#?}");
}

/// A root that holds a taxonomy and no tree, such as a package published as
/// its own repository, has no corpus root on disk, and that is not a defect
/// (#2117). The same root with a directory beside the taxonomy has a tree,
/// and the missing corpus root is one error again.
#[test]
fn a_root_that_holds_a_taxonomy_alone_has_no_corpus_root_to_report() {
    let root = Root::new("taxonomy-only", "", "");
    std::fs::remove_dir_all(root.at.join("docs")).expect("the docs go");
    std::fs::remove_dir_all(root.at.join(".headwater/ids")).expect("the claims go");
    let (text, json) = root.strict();
    assert_eq!(text.code, Some(0), "{text:?}");
    assert!(json.is_empty(), "{json:#?}");

    root.write("src/lib.rs", "// a tree beside the taxonomy\n");
    let (text, json) = root.strict();
    assert_eq!(text.code, Some(1), "{text:?}");
    holds(
        &text,
        &json,
        &[Expected {
            path: "docs",
            at: "docs",
            reason: "the corpus root is not a directory",
        }],
    );
}

/// A directory the walk could not read is one finding, and `docs/locked/**`
/// covers the directory itself. The case cannot run as root, which reads
/// every directory, so it says so and returns.
#[cfg(unix)]
#[test]
fn an_unreadable_directory_is_one_error_and_its_exclusion_covers_it() {
    use std::os::unix::fs::PermissionsExt;
    for (label, corpus) in [
        ("locked", String::new()),
        ("locked-x", excluding(&["docs/locked/**"])),
    ] {
        let root = Root::new(label, "", &corpus);
        root.write("docs/locked/inner.md", "# Inner\n");
        let locked = root.at.join("docs/locked");
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000))
            .expect("the directory is locked");
        if std::fs::read_dir(&locked).is_ok() {
            eprintln!("skipped: this process reads a directory with no read permission");
            return;
        }
        let (text, json) = root.strict();
        match corpus.is_empty() {
            true => {
                assert_eq!(text.code, Some(1), "{text:?}");
                holds(
                    &text,
                    &json,
                    &[Expected {
                        path: "docs/locked",
                        at: "docs/locked",
                        reason: "a directory this walk could not read",
                    }],
                );
            }
            false => {
                assert!(json.is_empty(), "{json:#?}");
                assert_eq!(text.code, Some(0), "{text:?}");
            }
        }
    }
}

/// A name that is not UTF-8 and a file that does not open are one error each,
/// and each remedy follows its class: rename the one, and repair or exclude
/// the other. The file with no read permission cannot fail to open for a
/// process that runs as root, so the case says so and returns.
#[cfg(unix)]
#[test]
fn a_name_that_is_not_utf8_and_a_file_that_does_not_open_are_one_error_each() {
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::PermissionsExt;
    let root = Root::new("name-io", "", "");
    let named = root
        .at
        .join("docs")
        .join(std::ffi::OsStr::from_bytes(b"bad\xff.md"));
    std::fs::write(&named, "# Bad name\n").expect("the file with a bad name writes");
    root.write("docs/shut.md", "---\ntitle: Shut\n---\n\n# Shut\n");
    let shut = root.at.join("docs/shut.md");
    std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(0o000))
        .expect("the file is shut");
    if std::fs::read(&shut).is_ok() {
        eprintln!("skipped: this process reads a file with no read permission");
        return;
    }
    let (text, json) = root.strict();
    assert_eq!(text.code, Some(1), "{text:?}");
    assert_eq!(json.len(), 2, "{json:#?}");
    let name = json
        .iter()
        .find(|finding| finding.path.starts_with("docs/bad"))
        .expect("the name that is not UTF-8 is a finding");
    assert_eq!(name.severity, "error", "{name:#?}");
    assert!(name.remediation.contains("UTF-8"), "{name:#?}");
    assert!(!name.remediation.contains("corpus.exclude"), "{name:#?}");
    let io = json
        .iter()
        .find(|finding| finding.path == "docs/shut.md")
        .expect("the file that does not open is a finding");
    assert_eq!(io.severity, "error", "{io:#?}");
    assert!(io.message.contains("docs/shut.md"), "{io:#?}");
    assert!(io.remediation.contains("corpus.exclude"), "{io:#?}");
}

/// A comment header that does not load on a comment shelf is the same error,
/// at the line of the header that broke, and the remediation names no fence.
#[test]
fn a_broken_comment_header_on_a_comment_shelf_is_one_error_at_its_line() {
    let root = Root::new("feature", SCENARIOS, "");
    root.write(
        "docs/scenarios/login.feature",
        "# ---\n# id: ACME-DR-0020\nnot a comment line\n# ---\nFeature: login\n",
    );
    let (text, json) = root.strict();
    assert_eq!(text.code, Some(1), "{text:?}");
    holds(
        &text,
        &json,
        &[Expected {
            path: "docs/scenarios/login.feature",
            at: "docs/scenarios/login.feature:3:1",
            reason: "does not open with `# `",
        }],
    );
    assert!(!json[0].remediation.contains("---"), "{json:#?}");
}

/// `infer --write` records an unreadable file and a dangling link as debt,
/// and a strict run then passes: the second exit for a tree that goes red on
/// upgrade.
#[cfg(unix)]
#[test]
fn infer_write_holds_an_unreadable_file_and_a_dangling_link() {
    let root = Root::new("infer", "", "");
    root.make(Defect::Unclosed, UNCLOSED);
    root.make(Defect::Dangling, "docs/dangling.md");
    let (before, _) = root.strict();
    assert_eq!(before.code, Some(1), "{before:?}");
    let inferred = root.run(&[
        "infer",
        "--owner",
        "the entry-unread test",
        "--until",
        "2099-12-31",
        "--write",
    ]);
    assert_eq!(inferred.code, Some(0), "{inferred:?}");
    let (after, _) = root.strict();
    assert_eq!(after.code, Some(0), "{after:?}");
}

/// A warm run. An entry that breaks after the cache was written is reported,
/// and the finding goes once it is repaired. Neither row carries a document,
/// so only the set in the key moves.
#[cfg(unix)]
#[test]
fn a_warm_run_reports_an_entry_that_breaks_and_drops_it_once_repaired() {
    let root = Root::new("warm", "", "");
    let (clean, _) = root.strict();
    assert_eq!(clean.code, Some(0), "{clean:?}");

    root.make(Defect::Unclosed, UNCLOSED);
    root.make(Defect::Dangling, "docs/dangling.md");
    let (broken, json) = root.strict();
    assert_eq!(broken.code, Some(1), "{broken:?}");
    assert_eq!(json.len(), 2, "{json:#?}");

    root.write(
        UNCLOSED,
        TYPED.replace("ACME-DR-0001", "ACME-DR-0012").as_str(),
    );
    std::fs::remove_file(root.at.join("docs/dangling.md")).expect("the link is removed");
    std::os::unix::fs::symlink(
        "decisions/0001-a-decision-that-is-typed.md",
        root.at.join("docs/dangling.md"),
    )
    .expect("the link is repointed");
    let (repaired, json) = root.strict();
    assert!(json.is_empty(), "{json:#?}\n{}", repaired.out);
}

/// A file with no front matter is an ordinary corpus state, and this rule
/// does not read it.
#[test]
fn a_file_with_no_front_matter_gives_no_finding() {
    let root = Root::new("no-front-matter", "", "");
    root.write("docs/governance/plain.md", "# Plain\n\nNo front matter.\n");
    root.write("docs/README.md", "# Read me\n");
    let (text, json) = root.strict();
    assert!(text.of(RULE).is_empty(), "{}", text.out);
    assert!(json.is_empty(), "{json:#?}");
}
