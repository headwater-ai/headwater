// SPDX-License-Identifier: Apache-2.0
//! The operator-facing export fixture for an answer that one profile withholds.
//!
//! The fixture is a repository root rather than a library value. This file
//! invokes the built binary twice and gives both JSON artifacts to Python's
//! parser. The parser proves the answer exists only in the control artifact and
//! that the filtered artifact accounts for one withheld document.
//!
//! The parser is `python3`, which the pinned build container does not carry, so
//! its absence is a skip and `HEADWATER_STOCK_VALIDATOR` turns that skip into a
//! failure. That is the posture `crates/generate/tests/differential.rs` and
//! `crates/adapter/tests/fixtures.rs` already took, and this file was the one
//! of the three that did not: it called `.expect("Python runs")`, so the
//! container command in `engine/README.md` exited 101 on a machine with no
//! Python while that page said the differential suites skip there. Continuous
//! integration sets the variable, so nothing is softened where Python exists.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/answered-export")
}

/// A directory under the temporary directory that is removed when this value
/// is dropped, so a case that fails an assertion leaves nothing behind (#1158).
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl std::ops::Deref for Scratch {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for Scratch {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<std::ffi::OsStr> for Scratch {
    fn as_ref(&self) -> &std::ffi::OsStr {
        self.0.as_os_str()
    }
}

fn scratch() -> Scratch {
    let suffix = NEXT.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "headwater-cli-answered-export-{}-{suffix}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).expect("the scratch directory is made");
    Scratch(path)
}

fn export(root: &Path, profile: &str) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(["export", "--profile", profile, "--format", "json", "--root"])
        .arg(root)
        .output()
        .expect("the binary runs")
}

#[test]
fn stock_export_exposes_the_control_answer_and_the_filtered_tombstone() {
    let root = fixtures();
    let control = export(&root, "control");
    assert_eq!(
        control.status.code(),
        Some(0),
        "control export failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&control.stdout),
        String::from_utf8_lossy(&control.stderr)
    );
    let filtered = export(&root, "filtered");
    assert_eq!(
        filtered.status.code(),
        Some(0),
        "filtered export failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&filtered.stdout),
        String::from_utf8_lossy(&filtered.stderr)
    );

    // The withheld document declares no identifier, so the tombstone counts it
    // and lists no digest for it (HW-DR-0100). A digest of its path in that
    // list would be a leak of a name no anchor can use. The Python validator
    // below states the same, and this holds it where no `python3` runs.
    let filtered_text = String::from_utf8_lossy(&filtered.stdout);
    assert!(
        filtered_text.contains("\"identifiers\": []"),
        "the tombstone lists a digest for a document with no identifier:\n{filtered_text}"
    );

    let scratch = scratch();
    let control_path = scratch.join("control.json");
    let filtered_path = scratch.join("filtered.json");
    std::fs::write(&control_path, control.stdout).expect("the control artifact writes");
    std::fs::write(&filtered_path, filtered.stdout).expect("the filtered artifact writes");

    let required = std::env::var_os("HEADWATER_STOCK_VALIDATOR").is_some();
    let ran = Command::new("python3")
        .arg(root.join("verify.py"))
        .arg(&control_path)
        .arg(&filtered_path)
        .output();
    let parsed = match ran {
        Ok(output) if output.status.success() => output,
        other => {
            let reason = match other {
                Ok(output) => format!(
                    "the external parser rejected the differential\nstdout:\n{}\nstderr:\n{}",
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                ),
                Err(error) => error.to_string(),
            };
            assert!(
                !required,
                "HEADWATER_STOCK_VALIDATOR is set and the external parser did not \
                 run, so nothing pins the withheld answer: {reason}"
            );
            eprintln!(
                "note: the external parser did not run, so the withheld answer in \
                 this file is unpinned. Install `python3`, or set \
                 HEADWATER_STOCK_VALIDATOR to make its absence a failure.\n{reason}"
            );
            return;
        }
    };

    // Python writes its standard output in text mode, which ends each line
    // with CRLF on Windows. The differential is the parser's words and not the
    // export's bytes, so its line ends are read as LF on every platform.
    let actual = String::from_utf8(parsed.stdout)
        .expect("the parser writes UTF-8")
        .replace("\r\n", "\n");
    let record = root.join("export.record");
    if std::env::var_os("HEADWATER_BLESS").is_some() {
        std::fs::write(&record, &actual).expect("the record writes");
    } else {
        let expected = std::fs::read_to_string(&record)
            .unwrap_or_else(|error| panic!("{}: {error}", record.display()));
        assert_eq!(expected, actual, "the export differential moved");
    }
}

/// The member of a map, or `None` where the value is no map or lacks it.
fn member<'a>(value: &'a headwater_yaml::Value, key: &str) -> Option<&'a headwater_yaml::Value> {
    value
        .as_map()
        .and_then(|map| map.get(key))
        .map(|spanned| &spanned.value)
}

/// The text of a scalar member.
fn scalar(value: &headwater_yaml::Value, key: &str) -> Option<String> {
    member(value, key)
        .and_then(|value| value.as_scalar())
        .map(headwater_yaml::core_schema::as_str)
        .map(str::to_string)
}

/// The keys of a map, in the order the export wrote them.
fn keys(value: &headwater_yaml::Value) -> Vec<String> {
    value
        .as_map()
        .map(|map| {
            map.entries()
                .iter()
                .map(|entry| entry.key.value.clone())
                .collect()
        })
        .unwrap_or_default()
}

/// The elements of a sequence member, or none.
fn items<'a>(value: &'a headwater_yaml::Value, key: &str) -> Vec<&'a headwater_yaml::Value> {
    member(value, key)
        .and_then(|value| value.as_seq())
        .map(|items| items.iter().map(|item| &item.value).collect())
        .unwrap_or_default()
}

/// What a `counted` export writes, held against what distribution and
/// federation and HW-DR-0017 now state as shipped (#1436): one tombstone for
/// each rule that withheld a document, with the rule, the count and the
/// identifier digests, and no placeholder at the position of the cut. A
/// positional member on the tombstone, a second tombstone for the rule, or a
/// marker left in the graph where the withheld document stood fails here,
/// because the design text keeps that placeholder as a target only.
#[test]
fn a_counted_tombstone_is_one_entry_per_rule_and_the_graph_holds_no_placeholder() {
    let filtered = export(&fixtures(), "filtered");
    assert_eq!(
        filtered.status.code(),
        Some(0),
        "filtered export failed\nstderr:\n{}",
        String::from_utf8_lossy(&filtered.stderr)
    );
    let text = String::from_utf8_lossy(&filtered.stdout);
    let value = headwater_yaml::load(&text)
        .unwrap_or_else(|errors| panic!("the export does not parse: {errors:?}"))
        .value;

    let stones = items(&value, "tombstones");
    assert_eq!(
        stones.len(),
        1,
        "one rule withheld, so one tombstone:\n{text}"
    );
    let stone = stones[0];
    assert_eq!(
        keys(stone),
        ["rule", "documents", "identifiers"],
        "a counted tombstone carries the rule, the count and the digests, and no position:\n{text}"
    );
    assert_eq!(
        scalar(stone, "rule").as_deref(),
        Some("filtered.exclude.status")
    );
    assert_eq!(scalar(stone, "documents").as_deref(), Some("1"));
    assert!(
        items(stone, "identifiers").is_empty(),
        "the withheld document declares no identifier, so no digest is listed:\n{text}"
    );

    let graph = member(&value, "graph").expect("the export writes a `graph`");
    let paths: Vec<String> = items(graph, "documents")
        .into_iter()
        .map(|document| scalar(document, "path").expect("a document has a `path`"))
        .collect();
    assert_eq!(
        paths,
        ["docs/answers/context.md"],
        "the withheld document leaves no element in the graph:\n{text}"
    );
    for element in items(graph, "documents")
        .into_iter()
        .chain(items(graph, "edges"))
    {
        for marker in ["rule", "withheld", "tombstone"] {
            assert!(
                member(element, marker).is_none(),
                "a graph element carries `{marker}`, a placeholder for a withheld item:\n{text}"
            );
        }
    }

    let census = member(&value, "census").expect("the export writes a `census`");
    let reason = "withheld by the rule `filtered.exclude.status`";
    let counted: Vec<String> = items(census, "accounted for")
        .into_iter()
        .filter(|entry| scalar(entry, "class").as_deref() == Some("node"))
        .filter(|entry| scalar(entry, "reason").as_deref() == Some(reason))
        .map(|entry| scalar(entry, "count").expect("a census entry has a `count`"))
        .collect();
    assert_eq!(
        counted,
        [scalar(stone, "documents").expect("the tombstone has a count")],
        "the tombstone's count is not the census count under the same rule:\n{text}"
    );
}

/// The other half of "one entry per rule": the fixture above withholds one
/// document, so a tombstone written for each withheld document reads the same
/// there. Here one rule withholds two documents, and the export must write one
/// tombstone that counts both, as the census does.
#[test]
fn two_documents_one_rule_withholds_make_one_counted_tombstone_that_counts_both() {
    let root = scratch();
    copy_tree(&fixtures(), &root);
    std::fs::write(
        root.join("docs/answers/second.md"),
        "---\nstatus: draft\nsummary: A second draft answer.\ntitle: Second answer\n---\n\n\
         # Second answer\n\nA second draft that the filter withholds.\n",
    )
    .expect("the second draft writes");

    let filtered = export(&root, "filtered");
    assert_eq!(
        filtered.status.code(),
        Some(0),
        "filtered export failed\nstderr:\n{}",
        String::from_utf8_lossy(&filtered.stderr)
    );
    let text = String::from_utf8_lossy(&filtered.stdout);
    let value = headwater_yaml::load(&text)
        .unwrap_or_else(|errors| panic!("the export does not parse: {errors:?}"))
        .value;

    let stones = items(&value, "tombstones");
    let counts: Vec<(Option<String>, Option<String>)> = stones
        .iter()
        .map(|stone| (scalar(stone, "rule"), scalar(stone, "documents")))
        .collect();
    assert_eq!(
        counts,
        [(
            Some("filtered.exclude.status".to_string()),
            Some("2".to_string())
        )],
        "one rule withheld two documents, so one tombstone counts two:\n{text}"
    );

    let census = member(&value, "census").expect("the export writes a `census`");
    let counted: Vec<String> = items(census, "accounted for")
        .into_iter()
        .filter(|entry| scalar(entry, "class").as_deref() == Some("node"))
        .map(|entry| scalar(entry, "count").expect("a census entry has a `count`"))
        .collect();
    assert_eq!(
        counted,
        ["2"],
        "the census counts two withheld nodes:\n{text}"
    );
}

/// Copy a directory tree.
fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("the destination");
    for entry in std::fs::read_dir(from).expect("the source tree") {
        let entry = entry.expect("an entry");
        let target = to.join(entry.file_name());
        match entry.file_type().expect("a file type").is_dir() {
            true => copy_tree(&entry.path(), &target),
            false => {
                std::fs::copy(entry.path(), &target).expect("the copy");
            }
        }
    }
}

fn run(root: &Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(args)
        .arg("--root")
        .arg(root)
        .output()
        .expect("the binary runs")
}

fn status(output: &std::process::Output) -> (Option<i32>, String) {
    (
        output.status.code(),
        format!(
            "stdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ),
    )
}

/// `headwater export --into <dir>` writes each projection declared
/// `committed: false` under `dir`, at its declared path, and nothing in the tree
/// and nothing that is committed (HW-DR-0154). A site build runs it so that no
/// build step edits a tracked file.
#[test]
fn export_into_writes_the_uncommitted_export_under_the_directory_and_nothing_in_the_tree() {
    let root = scratch();
    copy_tree(&fixtures(), &root);
    std::fs::rename(root.join("packages"), root.join(".headwater/packages"))
        .expect("the package moves");
    let package = root.join(".headwater/packages/acme-answered-export/taxonomy.yml");
    let source = std::fs::read_to_string(&package).expect("the package reads");
    let declared = "    output: exports/control.json\n";
    assert!(source.contains(declared), "the fixture moved: {source}");
    std::fs::write(
        &package,
        source.replace(declared, &format!("{declared}    committed: false\n")),
    )
    .expect("the package writes");
    let (code, said) = status(&run(&root, &["taxonomy", "resolve"]));
    assert_eq!(code, Some(0), "the taxonomy does not resolve\n{said}");
    let (code, said) = status(&run(&root, &["generate"]));
    assert_eq!(code, Some(0), "`generate` failed\n{said}");

    let site = root.join("site-src");
    let into = site.to_string_lossy().to_string();
    let (code, said) = status(&run(&root, &["export", "--into", &into]));
    assert_eq!(code, Some(0), "`export --into` failed\n{said}");
    let bytes =
        std::fs::read_to_string(site.join("exports/control.json")).unwrap_or_else(|error| {
            panic!("the uncommitted export is not under --into: {error}\n{said}")
        });
    assert!(
        headwater_mark::built_at_publish("exports/control.json", &bytes),
        "the export says it is built at publish time:\n{bytes}"
    );
    assert!(
        !root.join("exports/control.json").exists(),
        "`export --into` wrote the uncommitted export in the tree\n{said}"
    );
    for committed in ["exports/filtered.json", ".headwater/corpus.json"] {
        assert!(
            !site.join(committed).exists(),
            "`export --into` wrote {committed}, which is committed and the tree already holds\n{said}"
        );
    }
    let (code, said) = status(&run(&root, &["export", "--into", &into, "--check"]));
    assert_eq!(code, Some(1), "`--into` takes no `--check`\n{said}");
}

/// A `graph_export` declared `committed: false` is written by `headwater
/// export` and by nothing else, and neither gate requires or compares it
/// ([#1261](https://github.com/headwater-ai/headwater/issues/1261)).
///
/// The generate crate holds the same table over its library functions. This
/// case holds the binary to it, because the verb picks which of those
/// functions runs: an `export` that called `write` in place of `publish`
/// would pass every library case and never produce the artifact.
#[test]
fn an_uncommitted_graph_export_is_written_by_export_and_not_by_generate() {
    let root = scratch();
    copy_tree(&fixtures(), &root);
    // The fixture keeps its package where engines before 0.2.0 read it, and
    // the member has to reach the lock, so the package moves and resolves.
    std::fs::rename(root.join("packages"), root.join(".headwater/packages"))
        .expect("the package moves");
    let package = root.join(".headwater/packages/acme-answered-export/taxonomy.yml");
    let source = std::fs::read_to_string(&package).expect("the package reads");
    let declared = "    output: exports/control.json\n";
    assert!(source.contains(declared), "the fixture moved: {source}");
    std::fs::write(
        &package,
        source.replace(declared, &format!("{declared}    committed: false\n")),
    )
    .expect("the package writes");
    let (code, said) = status(&run(&root, &["taxonomy", "resolve"]));
    assert_eq!(code, Some(0), "the taxonomy does not resolve\n{said}");
    let at = root.join("exports/control.json");

    let (code, said) = status(&run(&root, &["generate"]));
    assert_eq!(code, Some(0), "`generate` failed\n{said}");
    assert!(
        !at.exists(),
        "`generate` wrote an export declared as built at publish time\n{said}"
    );
    assert!(
        root.join("exports/filtered.json").exists(),
        "`generate` did not write the committed export beside it\n{said}"
    );
    for gate in [&["generate", "--check"][..], &["export", "--check"][..]] {
        let (code, said) = status(&run(&root, gate));
        assert_eq!(code, Some(0), "{gate:?} requires the absent file\n{said}");
    }

    let (code, said) = status(&run(&root, &["export"]));
    assert_eq!(code, Some(0), "`export` failed\n{said}");
    let bytes = std::fs::read_to_string(&at).unwrap_or_else(|error| {
        panic!("`export` did not write the publish-time file: {error}\n{said}")
    });
    // A plain `export`, with no `--at`, is how such a file is usually built,
    // and its marker must not claim a gate that never reads it (#1343).
    let marker = bytes
        .lines()
        .find(|line| line.contains("\"headwater:generated\""))
        .expect("the marker member");
    assert!(
        marker.contains("`headwater export` builds this file at publish time")
            && !marker.contains("`headwater generate --check` holds it"),
        "an undated uncommitted export claims a gate holds it: {marker}"
    );
    assert!(
        !bytes.contains("\"generated_at\""),
        "an export with no --at states a date\n{bytes}"
    );

    std::fs::write(&at, format!("{bytes}\n")).expect("the stale copy");
    for gate in [&["generate", "--check"][..], &["export", "--check"][..]] {
        let (code, said) = status(&run(&root, gate));
        assert_eq!(
            code,
            Some(0),
            "{gate:?} compares a stale local copy\n{said}"
        );
    }
}

/// `headwater export` prints the digest of each declared export it leaves on
/// disk, under its verdict line, in the form a `harvests` pin takes
/// ([#1310](https://github.com/headwater-ai/headwater/issues/1310)).
///
/// The second run writes nothing, and it prints the digest all the same: a
/// publisher who exported yesterday reads the pin from today's run.
/// `generate` prints no digest, because no pin is taken from it.
#[test]
fn export_prints_the_digest_of_each_declared_export_it_leaves_on_disk() {
    let root = scratch();
    copy_tree(&fixtures(), &root);
    std::fs::rename(root.join("packages"), root.join(".headwater/packages"))
        .expect("the package moves");
    let (code, said) = status(&run(&root, &["taxonomy", "resolve"]));
    assert_eq!(code, Some(0), "the taxonomy does not resolve\n{said}");

    for (pass, verdict) in [("first", "written"), ("second", "unchanged")] {
        let ran = run(&root, &["export"]);
        let (code, said) = status(&ran);
        assert_eq!(code, Some(0), "the {pass} `export` failed\n{said}");
        let out = String::from_utf8_lossy(&ran.stdout);
        let lines: Vec<&str> = out.lines().map(str::trim).collect();
        for path in ["exports/control.json", "exports/filtered.json"] {
            let bytes = std::fs::read(root.join(path)).expect("the export is on disk");
            let at = lines
                .iter()
                .position(|line| line.ends_with(path))
                .unwrap_or_else(|| panic!("the {pass} run names no {path}\n{said}"));
            assert!(
                lines[at + 1].starts_with(verdict),
                "the {pass} run's verdict on {path}\n{said}"
            );
            assert_eq!(
                lines[at + 2],
                format!("digest {}", headwater_hash::digest(&bytes)),
                "the {pass} run's digest of {path}\n{said}"
            );
        }
        assert_eq!(
            lines
                .iter()
                .filter(|line| line.starts_with("digest "))
                .count(),
            2,
            "one digest for each declared export\n{said}"
        );
    }

    let ran = run(&root, &["generate"]);
    let (code, said) = status(&ran);
    assert_eq!(code, Some(0), "`generate` failed\n{said}");
    assert!(
        !said.contains("digest "),
        "`generate` printed a digest\n{said}"
    );
}

/// A declared export that refuses before its first write writes no file
/// ([#1510](https://github.com/headwater-ai/headwater/issues/1510)).
///
/// `headwater generate` has kept this order since #1466. `export` is the
/// publish step, so a refusal after a partial write leaves a published
/// directory half updated. The unmarked file at `exports/filtered.json` is an
/// `Occupied` refusal, which the run knows before it writes, and the pending
/// `exports/control.json` must therefore not appear.
#[test]
fn a_refused_export_writes_no_declared_output() {
    let root = uncommitted_control();
    let control = root.join("exports/control.json");
    let filtered = root.join("exports/filtered.json");
    let authored = "{\"authored\": true}\n";
    std::fs::create_dir_all(root.join("exports")).expect("the directory");
    std::fs::write(&filtered, authored).expect("the authored file");
    assert!(!control.exists(), "the fixture already holds the export");

    let (code, said) = status(&run(&root, &["export"]));
    assert_eq!(code, Some(1), "`export` did not refuse\n{said}");
    assert!(
        !control.exists(),
        "`export` wrote a declared export before it refused\n{said}"
    );
    assert_eq!(
        std::fs::read_to_string(&filtered).expect("the authored file reads"),
        authored,
        "`export` changed the authored file it refused\n{said}"
    );
    assert!(
        said.contains("not written, because the run refused before it wrote this file"),
        "the report does not name the unwritten export\n{said}"
    );
    // A digest names a file that holds the run's bytes (#1310). The withheld
    // export is not on disk and the occupied one is authored, so neither has one.
    assert!(
        !said.contains("digest sha256:"),
        "a refused run printed a digest for a file it did not write\n{said}"
    );
    let stderr = said.split("\nstderr:\n").nth(1).expect("the stderr part");
    assert!(
        stderr.contains("wrote nothing and the tree is as it was"),
        "the refusal does not say the run wrote nothing\n{said}"
    );
    assert!(
        !stderr.contains("is not what this corpus and this lock produce"),
        "a withheld run also prints the drift sentence\n{said}"
    );

    // `--check` writes nothing in any state, so it withholds nothing, and its
    // sentence stays the drift sentence rather than the publish remedy.
    let (code, said) = status(&run(&root, &["export", "--check"]));
    assert_eq!(
        code,
        Some(1),
        "`export --check` accepted the authored file\n{said}"
    );
    let stderr = said.split("\nstderr:\n").nth(1).expect("the stderr part");
    assert!(
        stderr.contains("a declared export is not what this corpus and this lock produce")
            && !stderr.contains("wrote nothing"),
        "`export --check` did not end on the drift sentence\n{said}"
    );
    assert!(
        !said.contains("not written, because the run refused"),
        "`export --check` reports a withheld write\n{said}"
    );
}

/// The second refusal an export plan can raise withholds every write too: an
/// output whose marker the census does not read
/// ([#1510](https://github.com/headwater-ai/headwater/issues/1510)).
///
/// The generate crate holds this refusal over `write` alone, so without this
/// case a `publish` that withheld on `Occupied` and not on `MarkerUnread`
/// would pass every suite.
#[test]
fn an_export_whose_marker_the_census_would_not_read_writes_nothing() {
    let root = uncommitted_control();
    let package = root.join(".headwater/packages/acme-answered-export/taxonomy.yml");
    let source = std::fs::read_to_string(&package).expect("the package reads");
    let declared = "    output: exports/filtered.json\n";
    assert!(source.contains(declared), "the fixture moved: {source}");
    std::fs::write(
        &package,
        source.replace(declared, "    output: exports/filtered.yml\n"),
    )
    .expect("the package writes");
    let (code, said) = status(&run(&root, &["taxonomy", "resolve"]));
    assert_eq!(code, Some(0), "the taxonomy does not resolve\n{said}");
    assert!(
        !root.join("exports").exists(),
        "the fixture already holds exports"
    );

    let (code, said) = status(&run(&root, &["export"]));
    assert_eq!(code, Some(1), "`export` did not refuse\n{said}");
    assert!(
        !root.join("exports").exists(),
        "`export` wrote a declared export before it refused\n{said}"
    );
    let stdout = said.split("\nstderr:\n").next().expect("the stdout part");
    let control = stdout
        .split("exports/control.json")
        .nth(1)
        .expect("the report names control.json");
    assert!(
        control
            .lines()
            .nth(1)
            .is_some_and(|line| line
                .contains("not written, because the run refused before it wrote this file")),
        "the report does not name control.json as unwritten\n{said}"
    );
    let stderr = said.split("\nstderr:\n").nth(1).expect("the stderr part");
    assert!(
        stderr.contains("wrote nothing and the tree is as it was"),
        "the refusal does not say the run wrote nothing\n{said}"
    );
}

/// The answered-export fixture with its `control` export declared
/// `committed: false`, resolved into the lock.
fn uncommitted_control() -> Scratch {
    let root = scratch();
    copy_tree(&fixtures(), &root);
    std::fs::rename(root.join("packages"), root.join(".headwater/packages"))
        .expect("the package moves");
    let package = root.join(".headwater/packages/acme-answered-export/taxonomy.yml");
    let source = std::fs::read_to_string(&package).expect("the package reads");
    let declared = "    output: exports/control.json\n";
    assert!(source.contains(declared), "the fixture moved: {source}");
    std::fs::write(
        &package,
        source.replace(declared, &format!("{declared}    committed: false\n")),
    )
    .expect("the package writes");
    let (code, said) = status(&run(&root, &["taxonomy", "resolve"]));
    assert_eq!(code, Some(0), "the taxonomy does not resolve\n{said}");
    root
}

/// `headwater export --at` dates the export that `committed: false` declares,
/// and its marker says which verb builds it
/// ([#1343](https://github.com/headwater-ai/headwater/issues/1343)).
///
/// [Distribution and federation](../../../../docs/spec/distribution-and-federation.md) asks a filtered export that leaves the repository to state when it
/// was generated. An uncommitted export is that artifact, and no gate compares
/// it by byte, so the date the byte gate forbids elsewhere is allowed here. A
/// run whose plan holds a committed export is still refused whole, because a
/// date inside that one would fail `generate --check` on the next morning.
#[test]
fn export_at_dates_an_uncommitted_graph_export_and_refuses_a_committed_one() {
    let root = uncommitted_control();
    let (code, said) = status(&run(&root, &["generate"]));
    assert_eq!(code, Some(0), "`generate` failed\n{said}");
    let control = root.join("exports/control.json");
    let filtered = root.join("exports/filtered.json");
    let committed = std::fs::read_to_string(&filtered).expect("the committed export");

    // The whole plan holds the committed `filtered` export, so the date is
    // refused for the run, and nothing is written.
    let refused = run(&root, &["export", "--at", "2026-09-30"]);
    let (code, said) = status(&refused);
    assert_eq!(
        code,
        Some(1),
        "`export --at` dated a committed export\n{said}"
    );
    assert!(
        refused.stdout.is_empty(),
        "the refusal wrote a report\n{said}"
    );
    let stderr = String::from_utf8_lossy(&refused.stderr);
    assert!(
        stderr.contains("exports/filtered.json"),
        "the refusal does not name the committed output\n{said}"
    );
    assert!(
        !stderr.contains("exports/control.json"),
        "the refusal names the uncommitted output as committed\n{said}"
    );
    assert!(
        !control.exists(),
        "the refused run wrote the uncommitted export\n{said}"
    );
    assert_eq!(
        std::fs::read_to_string(&filtered).expect("the committed export"),
        committed,
        "the refused run rewrote the committed export"
    );

    let (code, said) = status(&run(
        &root,
        &["export", "--profile", "control", "--at", "2026-09-30"],
    ));
    assert_eq!(
        code,
        Some(0),
        "`export --at` refused an uncommitted export\n{said}"
    );
    let written = std::fs::read_to_string(&control).expect("the dated export");
    assert!(
        written.contains("\"generated_at\": \"2026-09-30\""),
        "the uncommitted export does not state the injected date\n{written}"
    );
    let marker = written
        .lines()
        .find(|line| line.contains("\"headwater:generated\""))
        .expect("the marker member");
    assert!(
        marker.contains("\"graph_export. ") && marker.contains("`headwater export`"),
        "the marker does not name the verb that builds the file: {marker}"
    );
    assert!(
        !marker.contains("`headwater generate --check` holds it"),
        "the marker claims a gate holds an export that no gate compares: {marker}"
    );
    assert!(
        committed.contains("`headwater generate --check` holds it"),
        "the committed export lost the marker its gate relies on\n{committed}"
    );

    for gate in [&["generate", "--check"][..], &["export", "--check"][..]] {
        let (code, said) = status(&run(&root, gate));
        assert_eq!(
            code,
            Some(0),
            "{gate:?} failed after the dated export\n{said}"
        );
    }
    // A second publish recognizes its own dated file rather than refusing to
    // overwrite it.
    let (code, said) = status(&run(
        &root,
        &["export", "--profile", "control", "--at", "2026-10-01"],
    ));
    assert_eq!(
        code,
        Some(0),
        "`export` refused its own earlier output\n{said}"
    );
    let rewritten = std::fs::read_to_string(&control).expect("the dated export");
    assert!(
        rewritten.contains("\"generated_at\": \"2026-10-01\""),
        "the second publish did not rewrite the date\n{rewritten}"
    );
}

/// Only a committed *graph export* refuses `--at`. A committed projection of
/// another kind, such as a shelf index, is not in `export`'s plan, and a
/// corpus that declares one still dates its uncommitted exports.
#[test]
fn export_at_is_not_refused_by_a_committed_projection_of_another_kind() {
    let root = uncommitted_control();
    let package = root.join(".headwater/packages/acme-answered-export/taxonomy.yml");
    let source = std::fs::read_to_string(&package).expect("the package reads");
    let filtered = "    output: exports/filtered.json\n";
    let projections = "projections:\n";
    assert!(
        source.contains(filtered) && source.contains(projections),
        "the fixture moved: {source}"
    );
    let source = source
        .replace(filtered, &format!("{filtered}    committed: false\n"))
        .replace(
            projections,
            "projections:\n  - {kind: shelf_index, for: [answers], output: \"{shelf}/README.md\"}\n",
        );
    std::fs::write(&package, source).expect("the package writes");
    let (code, said) = status(&run(&root, &["taxonomy", "resolve"]));
    assert_eq!(code, Some(0), "the taxonomy does not resolve\n{said}");

    let (code, said) = status(&run(&root, &["export", "--at", "2026-09-30"]));
    assert_eq!(
        code,
        Some(0),
        "a committed shelf index refused `--at` over uncommitted exports\n{said}"
    );
    for name in ["control", "filtered"] {
        let written = std::fs::read_to_string(root.join(format!("exports/{name}.json")))
            .unwrap_or_else(|error| panic!("`export` did not write {name}: {error}\n{said}"));
        assert!(
            written.contains("\"generated_at\": \"2026-09-30\""),
            "{name} does not state the injected date\n{written}"
        );
    }
    assert!(
        !root.join("docs/answers/README.md").exists(),
        "`export` wrote the shelf index\n{said}"
    );
}

/// `--at` with `--check` is refused, because nothing `--check` compares
/// carries a date.
#[test]
fn export_at_is_refused_with_check() {
    let root = uncommitted_control();
    let (code, said) = status(&run(&root, &["export", "--check", "--at", "2026-09-30"]));
    assert_eq!(code, Some(1), "`export --check --at` ran\n{said}");
    assert!(
        said.contains("'--check' cannot be used with '--at <date>'"),
        "`export --check --at` is not refused as a conflict of the two flags\n{said}"
    );
}

/// `headwater derived` names `headwater export` as the producer of a graph
/// export that only `export` builds, and keeps `headwater generate` for the
/// committed export beside it
/// ([#1415](https://github.com/headwater-ai/headwater/issues/1415)).
///
/// Both files carry the generated-file marker. What tells them apart is the
/// text the marker states, so a report that decided the producer by the
/// marker's presence named `headwater generate` as the command to rebuild a
/// file that `generate` never writes.
#[test]
fn derived_names_export_as_the_producer_of_an_uncommitted_graph_export() {
    let root = uncommitted_control();
    let (code, said) = status(&run(&root, &["generate"]));
    assert_eq!(code, Some(0), "`generate` failed\n{said}");
    let (code, said) = status(&run(&root, &["export"]));
    assert_eq!(code, Some(0), "`export` failed\n{said}");

    let output = run(&root, &["derived"]);
    let (code, said) = status(&output);
    // The fixture commits no `.gitattributes`, so a fold may be reported as
    // undeclared, and that exits 1. A crash is neither.
    assert!(
        matches!(code, Some(0) | Some(1)),
        "`derived` did not report\n{said}"
    );
    let stdout = String::from_utf8_lossy(&output.stdout);

    // The block each listed path sits in, keyed by the heading above it. A
    // heading is indented two spaces and a path four, and any other line ends
    // the block, so a path the shape section lists later is never read as a
    // producer's.
    let mut blocks: Vec<(String, Vec<String>)> = Vec::new();
    for line in stdout.lines() {
        if let Some(path) = line.strip_prefix("    ") {
            if let Some((_, paths)) = blocks.last_mut() {
                paths.push(path.trim().to_string());
            }
        } else if let Some(heading) = line.strip_prefix("  ") {
            let command = heading.split(" — ").next().unwrap_or("");
            blocks.push((command.to_string(), Vec::new()));
        } else {
            blocks.push((String::new(), Vec::new()));
        }
    }
    let listed_under = |command: &str, path: &str| {
        blocks
            .iter()
            .any(|(named, paths)| named == command && paths.iter().any(|p| p == path))
    };
    assert!(
        listed_under("headwater export", "exports/control.json"),
        "the publish-time export is not listed under `headwater export`\n{stdout}"
    );
    assert!(
        !listed_under("headwater generate", "exports/control.json"),
        "the publish-time export is listed under `headwater generate`\n{stdout}"
    );
    assert!(
        listed_under("headwater generate", "exports/filtered.json"),
        "the committed export is not listed under `headwater generate`\n{stdout}"
    );
    assert!(
        !listed_under("headwater export", "exports/filtered.json"),
        "the committed export is listed under `headwater export`\n{stdout}"
    );
}

/// The repository this test tree sits in.
fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// The heading on the interface page that the member table sits under.
const MEMBER_TABLE: &str = "### The graph export, member by member";

/// Rows of the member table that no run of this case reaches, each with the
/// reason. Every entry is a member that nothing here proves the export writes,
/// so the list stays short and each entry names why no run reaches it.
const UNREACHED: &[(&str, &str)] = &[
    // The native target claims no loss, so `loss_set` is always empty in a
    // `json` artifact. The rows state the shape the envelope shares with the
    // other targets.
    ("loss_set[].class", "the json target writes no loss"),
    ("loss_set[].name", "the json target writes no loss"),
    ("loss_set[].reason", "the json target writes no loss"),
    // A node or an edge that the census cannot account for is an emitter
    // defect: the verb writes the artifact and exits 1, and this case accepts
    // only a run that exits 0, which holds none.
    (
        "census.unaccounted for[].class",
        "an unaccounted item fails the run",
    ),
    (
        "census.unaccounted for[].name",
        "an unaccounted item fails the run",
    ),
    (
        "census.unaccounted for[].at",
        "an unaccounted item fails the run",
    ),
    // This repository resolves every relation, and the fixture declares none,
    // so no edge here has an unbound target.
    (
        "graph.edges[].target.reason",
        "no corpus here has an unbound edge",
    ),
    // A `withheld` target needs a resolver that withholds an anchor under a
    // declared export filter, and neither corpus here has one.
    (
        "graph.edges[].target.rule",
        "no resolver here withholds an anchor",
    ),
    // `headwater export` binds a lock file before it writes, so it always
    // states the digest. The absence is what a library caller with no lock
    // file gets, and `generate/src/export.rs` holds that.
    ("source.lock_absent", "the verb always reads a lock file"),
];

/// Every member path of one JSON value, with `[]` for an element of an array.
/// The walk does not descend into `facets` or `attributes`, whose keys come
/// from the corpus and not from the export.
fn member_paths(value: &headwater_yaml::Value, at: &str, into: &mut Vec<String>) {
    if let Some(map) = value.as_map() {
        for entry in map.entries() {
            let key = &entry.key.value;
            let path = match at {
                "" => key.clone(),
                _ => format!("{at}.{key}"),
            };
            if !into.contains(&path) {
                into.push(path.clone());
            }
            if key != "facets" && key != "attributes" {
                member_paths(&entry.value.value, &path, into);
            }
        }
    } else if let Some(items) = value.as_seq() {
        for item in items {
            member_paths(&item.value, &format!("{at}[]"), into);
        }
    }
}

/// The member column of each row of the table under [`MEMBER_TABLE`].
fn page_members(page: &str) -> Vec<String> {
    let mut rows = Vec::new();
    for line in page
        .lines()
        .skip_while(|line| *line != MEMBER_TABLE)
        .skip(1)
        .take_while(|line| !line.starts_with('#'))
    {
        let Some(row) = line.strip_prefix("| `") else {
            continue;
        };
        let Some((member, _)) = row.split_once("` |") else {
            continue;
        };
        rows.push(member.to_string());
    }
    rows
}

/// The version the page states as current, from the sentence that states it.
fn page_version(page: &str) -> Option<String> {
    let (_, after) = page.split_once("The current version is `")?;
    let (version, _) = after.split_once('`')?;
    Some(version.to_string())
}

/// The interface page for `headwater export` names every member the graph
/// export writes, and the version it states is the one the export writes
/// (#1308).
///
/// Two runs: the repository itself, which reaches the documents, anchors and
/// edges, and the fixture's filtered profile with a date, which reaches the
/// tombstone grain, the generation date and the counted tombstones. A member
/// that either run writes and the page lacks fails the case by name. A row
/// that no run reaches fails it too, unless [`UNREACHED`] names why, so the
/// table cannot keep a member the export stopped writing.
#[test]
fn every_member_the_graph_export_writes_is_named_on_its_page() {
    let repository = repository();
    let runs = [
        run(&repository, &["export", "--format", "json"]),
        run(
            &fixtures(),
            &[
                "export",
                "--profile",
                "filtered",
                "--format",
                "json",
                "--at",
                "2026-01-01",
            ],
        ),
    ];
    let mut written = Vec::new();
    let mut versions = Vec::new();
    for output in &runs {
        let (code, said) = status(output);
        assert_eq!(code, Some(0), "the export failed\n{said}");
        let text = String::from_utf8_lossy(&output.stdout);
        let value = headwater_yaml::load(&text)
            .unwrap_or_else(|errors| panic!("the export does not parse: {errors:?}"))
            .value;
        member_paths(&value, "", &mut written);
        versions.push(
            value
                .as_map()
                .and_then(|map| map.get("version"))
                .and_then(|spanned| spanned.value.as_scalar())
                .map(headwater_yaml::core_schema::as_str)
                .map(str::to_string)
                .expect("the export writes a `version`"),
        );
    }

    // An export states exactly one of `source.commit` and
    // `source.commit_absent`, and which one depends on whether the work tree
    // this test runs in has a change. So one written counts for both here,
    // and `harvest_schemes.rs` holds each of the two in a tree it controls.
    let commit = ["source.commit", "source.commit_absent"];
    assert!(
        commit
            .iter()
            .any(|member| written.iter().any(|one| one == member)),
        "every export states a commit or why it states none: {written:?}"
    );
    for member in commit {
        if !written.iter().any(|one| one == member) {
            written.push(member.to_string());
        }
    }

    let path = repository.join("docs/interfaces/headwater-export.md");
    let page = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let named = page_members(&page);

    let unnamed: Vec<&String> = written
        .iter()
        .filter(|member| !named.contains(member))
        .collect();
    assert!(
        unnamed.is_empty(),
        "the graph export writes members that {} does not name under `{MEMBER_TABLE}`: {unnamed:?}",
        path.display()
    );

    let unseen: Vec<&String> = named
        .iter()
        .filter(|member| !written.contains(member))
        .filter(|member| !UNREACHED.iter().any(|(row, _)| row == member))
        .collect();
    assert!(
        unseen.is_empty(),
        "{} names members that no run writes and that no entry of UNREACHED explains: {unseen:?}",
        path.display()
    );
    for (row, why) in UNREACHED {
        assert!(
            named.iter().any(|member| member == row),
            "UNREACHED names `{row}` ({why}), and the page has no such row"
        );
        assert!(
            !written.iter().any(|member| member == row),
            "UNREACHED names `{row}` ({why}), and a run wrote it: take it off the list"
        );
    }

    let stated = page_version(&page)
        .unwrap_or_else(|| panic!("{} states no current version", path.display()));
    for version in versions {
        assert_eq!(
            version,
            stated,
            "the export writes version {version} and {} states {stated}",
            path.display()
        );
    }
}

/// The how-to that cuts the JSON Schema export for tools outside Headwater.
const SCHEMA_GUIDE: &str = "docs/how-to/use-the-json-schema-export-in-your-editor-and-ci.md";

/// The one `python` block of [`SCHEMA_GUIDE`] whose first line is `# <file>`.
fn schema_guide_script(file: &str) -> String {
    let path = repository().join(SCHEMA_GUIDE);
    let page = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let opening = format!("```python\n# {file}\n");
    let found: Vec<&str> = page
        .split(opening.as_str())
        .skip(1)
        .map(|rest| rest.split("```").next().expect("the block has a body"))
        .collect();
    assert_eq!(
        found.len(),
        1,
        "{} holds {} python blocks that open with `# {file}`",
        path.display(),
        found.len()
    );
    found[0].to_string()
}

/// One JSON file, or one JSON text, as a value of the in-tree reader.
fn json_value(text: &str, name: &str) -> headwater_yaml::Value {
    headwater_yaml::load(text)
        .unwrap_or_else(|errors| panic!("{name} does not parse: {errors:?}"))
        .value
}

/// The string under `key` of a mapping, where there is one.
fn text_member(value: &headwater_yaml::Value, key: &str) -> Option<String> {
    value
        .as_map()?
        .get(key)?
        .value
        .as_scalar()
        .map(headwater_yaml::core_schema::as_str)
        .map(str::to_string)
}

/// Every `$ref` target below `value`.
fn references(value: &headwater_yaml::Value, into: &mut Vec<String>) {
    into.extend(text_member(value, "$ref"));
    if let Some(map) = value.as_map() {
        for entry in map.entries() {
            references(&entry.value.value, into);
        }
    } else if let Some(items) = value.as_seq() {
        for item in items {
            references(&item.value, into);
        }
    }
}

/// The script that the how-to prints cuts the export of this repository into a
/// usable schema for every binding (#2787).
///
/// The script is read off the page, so the page and the shape of the export
/// cannot drift apart. This repository is the corpus because it has the case
/// that the standard package alone does not: a shelf with more than one kind,
/// whose binding points at `#`. A script with no branch for `#` stops on it.
///
/// The runs of the page over `remark` and Neovim are not here, because each
/// needs a download. The page states the versions that ran.
#[test]
fn the_splitter_the_guide_prints_writes_a_usable_schema_for_every_binding() {
    let script = schema_guide_script("split_schema.py");
    let exported = run(&repository(), &["export", "--format", "jsonschema"]);
    let (code, said) = status(&exported);
    assert_eq!(code, Some(0), "the export failed\n{said}");

    let work = scratch();
    std::fs::create_dir_all(&work).expect("the scratch directory is made");
    std::fs::write(work.join("split_schema.py"), script).expect("the script writes");

    // What an earlier run left: a schema that its map names two times, because
    // two globs can take one schema, whose kind the
    // taxonomy no longer has, and a file that no run of the script wrote.
    let schemas = work.join("schemas");
    std::fs::create_dir_all(&schemas).expect("the schema directory is made");
    for (name, text) in [
        (
            "bindings.json",
            "[{\"path\": \"docs/gone/**\", \"schema\": \"schemas/gone.json\"},\n \
             {\"path\": \"docs/other/**\", \"schema\": \"schemas/gone.json\"}]\n",
        ),
        ("gone.json", "{}\n"),
        ("mine.json", "{}\n"),
    ] {
        std::fs::write(schemas.join(name), text).expect("the earlier file writes");
    }

    // The first run is that of a new reader, into a directory that is not there.
    let split = |into: &str| printed_script(&work, &["split_schema.py", into], &exported.stdout);
    let Some(first) = split("fresh") else {
        return;
    };
    let later = split("schemas").expect("python3 ran a moment ago");
    for output in [&first, &later] {
        let (code, said) = status(output);
        assert_eq!(code, Some(0), "the script the guide prints failed\n{said}");
    }
    assert!(
        !schemas.join("gone.json").exists(),
        "the script keeps a schema that its last run wrote and that no binding uses now"
    );
    assert!(
        schemas.join("mine.json").exists(),
        "the script removes a file that it did not write"
    );

    let read = |name: &str| {
        std::fs::read_to_string(work.join(name)).unwrap_or_else(|error| panic!("{name}: {error}"))
    };
    let map = json_value(&read("schemas/bindings.json"), "schemas/bindings.json");
    let mapped = path_schema_pairs(&map);
    let fresh = json_value(&read("fresh/bindings.json"), "fresh/bindings.json");
    for (_, schema) in path_schema_pairs(&fresh) {
        assert!(
            schema.starts_with("fresh/") && work.join(&schema).exists(),
            "the map of `fresh` names `{schema}`, which is not a schema that the run wrote"
        );
    }

    let export = json_value(&String::from_utf8_lossy(&exported.stdout), "the export");
    let bindings = export
        .as_map()
        .and_then(|map| map.get("headwater:bindings"))
        .and_then(|bindings| bindings.value.as_seq())
        .expect("the export states its bindings");
    assert_eq!(
        mapped.len(),
        bindings.len(),
        "the map holds one glob for each binding: {mapped:?}"
    );

    let root_branches = export
        .as_map()
        .and_then(|map| map.get("allOf"))
        .and_then(|all| all.value.as_seq())
        .map_or(0, <[_]>::len);

    let mut roots = 0;
    for binding in bindings {
        let path = text_member(&binding.value, "path").expect("a binding has a path");
        let pointer = text_member(&binding.value, "schema").expect("a binding has a schema");
        let (_, name) = mapped
            .iter()
            .find(|(glob, _)| *glob == path)
            .unwrap_or_else(|| panic!("no schema of the map takes `{path}`"));
        let schema = json_value(&read(name), name);
        let members = schema.as_map().expect("a schema is an object");
        assert!(
            members.get("$schema").is_none(),
            "{name} states a `$schema`, and the remark plugin of the guide refuses the dialect"
        );

        if pointer == "#" {
            roots += 1;
            assert_eq!(
                text_member(&schema, "type").as_deref(),
                Some("object"),
                "{name} passes front matter that is not a mapping"
            );
            let branches = members
                .get("allOf")
                .and_then(|all| all.value.as_seq())
                .unwrap_or_else(|| panic!("{name} takes `{path}`, and it has no `allOf`"));
            assert!(!branches.is_empty(), "{name} selects no kind for `{path}`");
            assert_eq!(
                branches.len(),
                root_branches,
                "{name} does not hold every branch of the root of the export"
            );
        } else {
            assert_eq!(
                text_member(&schema, "$ref").as_deref(),
                Some(pointer.as_str()),
                "{name} takes `{path}`, whose binding points at `{pointer}`"
            );
        }

        let defined = members
            .get("$defs")
            .and_then(|defs| defs.value.as_map())
            .unwrap_or_else(|| panic!("{name} has no `$defs`"));
        let mut targets = Vec::new();
        references(&schema, &mut targets);
        assert!(!targets.is_empty(), "{name} points at no definition");
        for target in targets {
            let kind = target
                .strip_prefix("#/$defs/")
                .unwrap_or_else(|| panic!("{name} points at `{target}`"))
                .replace("~1", "/")
                .replace("~0", "~");
            assert!(
                defined.get(&kind).is_some(),
                "{name} points at `{target}`, and its `$defs` does not hold it"
            );
        }
    }
    assert!(
        roots > 0,
        "no binding of this repository points at `#`, so nothing here ran that branch"
    );
}

/// Each `path` and `schema` of a list of bindings, in the order of the list.
fn path_schema_pairs(list: &headwater_yaml::Value) -> Vec<(String, String)> {
    list.as_seq()
        .expect("the bindings are a list")
        .iter()
        .map(|one| {
            (
                text_member(&one.value, "path").expect("a binding has a path"),
                text_member(&one.value, "schema").expect("a binding has a schema"),
            )
        })
        .collect()
}

/// `python3 <args>` in `work`, over `input`: `None` where no `python3` runs,
/// which `HEADWATER_JSON_ORACLE` makes a failure.
fn printed_script(work: &Path, args: &[&str], input: &[u8]) -> Option<std::process::Output> {
    use std::io::Write as _;

    let spawned = Command::new("python3")
        .args(args)
        .current_dir(work)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn();
    match spawned {
        Ok(mut child) => {
            // A script that stops before it reads leaves a broken pipe here,
            // and its own status is the finding.
            let _ = child
                .stdin
                .take()
                .expect("the script has a standard input")
                .write_all(input);
            Some(child.wait_with_output().expect("the script ends"))
        }
        Err(error) => {
            assert!(
                std::env::var_os("HEADWATER_JSON_ORACLE").is_none(),
                "HEADWATER_JSON_ORACLE is set and `python3` did not run: {error}"
            );
            eprintln!("note: `python3` did not run ({error}), so nothing ran the printed script");
            None
        }
    }
}

/// The splitter that the how-to prints lists the bindings from the least
/// specific glob to the most specific, by the order of the engine (#2787).
///
/// The tools of the page take the last glob that matches a file, so this order
/// is what gives a file of a nested shelf to the inner shelf alone. The list
/// goes in reversed, and `Pattern::specificity` is the judge. Each neighbor in
/// it is a pair that a simpler key gets wrong: the length of the glob, the
/// number of its segments, or the count of its literal characters alone. The
/// engine counts a literal segment in bytes and a segment with a wildcard in
/// characters, and the four names with `abcd` or an accent hold that.
#[test]
fn the_splitter_the_guide_prints_orders_the_globs_as_the_engine_does() {
    let ordered = [
        "*/a-long-name-that-is-literal/**",
        "docs/**",
        "docs/*/**",
        "docs/*/*/*/**",
        "docs/ééé*.md",
        "docs/abcd*.md",
        "docs/**/a-long-name-that-is-literal/*.md",
        "docs/*/contracts/**",
        "docs/a/**",
        "docs/abcd/**",
        "docs/ééé/**",
        "docs/decisions/**",
        "docs/a/b/**",
        "docs/decisions/proposals/**",
    ];
    let rank = |glob: &str| headwater_meta::pattern::Pattern::new(glob).specificity();
    for pair in ordered.windows(2) {
        assert!(
            rank(pair[0]) <= rank(pair[1]),
            "the engine does not rank {pair:?} in this order"
        );
    }
    let bindings: Vec<String> = ordered
        .iter()
        .rev()
        .map(|glob| format!("{{\"path\": \"{glob}\", \"schema\": \"#/$defs/one\"}}"))
        .collect();
    let export = format!(
        "{{\"$defs\": {{\"one\": {{}}}}, \"headwater:bindings\": [{}]}}",
        bindings.join(", ")
    )
    // Python on Windows does not read its standard input as UTF-8.
    .replace('é', "\\u00e9");

    let work = scratch();
    std::fs::create_dir_all(&work).expect("the scratch directory is made");
    std::fs::write(
        work.join("split_schema.py"),
        schema_guide_script("split_schema.py"),
    )
    .expect("the script writes");
    let Some(output) = printed_script(&work, &["split_schema.py", "schemas"], export.as_bytes())
    else {
        return;
    };
    let (code, said) = status(&output);
    assert_eq!(code, Some(0), "the script the guide prints failed\n{said}");
    let text = std::fs::read_to_string(work.join("schemas/bindings.json")).expect("the list");
    let written = path_schema_pairs(&json_value(&text, "schemas/bindings.json"));
    assert_eq!(written.len(), ordered.len());
    for pair in written.windows(2) {
        assert!(
            rank(&pair[0].0) <= rank(&pair[1].0),
            "`{}` is before `{}`, and the engine ranks it higher",
            pair[0].0,
            pair[1].0
        );
    }
}

/// The check script that the how-to prints reads every file that has front
/// matter, skips the globs it is given, and says where each error is (#2787).
///
/// `jsonschema` and `yaml` are stand-ins here, because the test hosts carry
/// neither. The stand-in reports one error for each file that the script gives
/// it, with the title of the schema. Front matter that says `clean` has no
/// error, and front matter that says `twice` has two. The verdicts of the real
/// packages are the runs that the page states.
#[test]
fn the_check_script_the_guide_prints_reads_every_file_with_front_matter() {
    let work = scratch();
    for directory in [
        "schemas",
        "docs/sub",
        "docs/skipped",
        "docs/deep/er",
        // A path that no host can open as a file.
        "docs/folder.md",
        "more",
    ] {
        std::fs::create_dir_all(work.join(directory)).expect("the directory is made");
    }
    let script = schema_guide_script("check_front_matter.py");
    let yaml = r#"class YAMLError(Exception):
    pass


def safe_load(text):
    if "unbuilt" in text:
        raise ValueError("month must be in 1..12")
    if "bool" in text:
        raise KeyError("nope")
    if "timestamp" in text:
        raise AttributeError("no group")
    if "!!int" in text:
        raise IndexError("string index out of range")
    if "broken" in text:
        raise YAMLError("mapping values\n  are not allowed here")
    return text
"#;
    let jsonschema = r#"class Found:
    def __init__(self, path, message):
        self.path, self.message = path, message


class Draft202012Validator:
    def __init__(self, schema):
        self.title = schema["title"]

    def iter_errors(self, value):
        if "clean" in value:
            return []
        path = ["relations", 0] if "located" in value else []
        found = [Found(path, f"{self.title}: {value.strip()}")]
        return found + [Found([], "again")] if "twice" in value else found
"#;
    let bindings = r#"[
  {"path": "docs/**", "schema": "schemas/one.json"},
  {"path": "more/**", "schema": "schemas/one.json"},
  {"path": "docs/sub/**", "schema": "schemas/two.json"}
]
"#;
    for (name, text) in [
        ("check_front_matter.py", script.as_str()),
        ("yaml.py", yaml),
        ("jsonschema.py", jsonschema),
        ("schemas/one.json", "{\"title\": \"one\"}\n"),
        ("schemas/two.json", "{\"title\": \"two\"}\n"),
        ("schemas/bindings.json", bindings),
        ("docs/bool.md", "---\nx: !!bool nope\n---\n"),
        ("docs/broken.md", "---\nstatus: broken\n---\n"),
        ("docs/clean.md", "---\nstatus: clean\n---\n\n# One\n"),
        (
            "docs/crlf.md",
            "---\r\nstatus: crlf\r\n---\r\n\r\n# Two\r\n",
        ),
        // The first line opens no block, so neither file has front matter.
        ("docs/dashes.md", "----\nstatus: dashes\n---\n"),
        ("docs/dashed.md", "--- x\nstatus: dashed\n---\n"),
        ("docs/deep/er/deep.md", "---\nstatus: deep\n---\n"),
        (
            "docs/mark.md",
            "\u{feff}---\nstatus: mark\n---\n\n# Three\n",
        ),
        ("docs/int.md", "---\nx: !!int \"\"\n---\n"),
        ("docs/none.md", "# Four\n"),
        ("docs/other.txt", "---\nstatus: text\n---\n"),
        ("docs/skipped/vendor.md", "---\nstatus: vendor\n---\n"),
        // Two globs match this file, and the most specific one is last.
        ("docs/sub/nested.md", "---\nstatus: located\n---\n"),
        ("docs/timestamp.md", "---\nx: !!timestamp nope\n---\n"),
        ("docs/twice.md", "---\nstatus: twice\n---\n"),
        ("docs/unbuilt.md", "---\ncreated: unbuilt\n---\n"),
        ("more/second.md", "---\nstatus: second\n---\n"),
    ] {
        std::fs::write(work.join(name), text).expect("the file writes");
    }
    std::fs::write(work.join("docs/latin.md"), b"---\nstatus: \xff\n---\n").expect("it writes");

    let check = |skipped: &[&str]| {
        let args: Vec<&str> = ["check_front_matter.py"]
            .iter()
            .chain(skipped)
            .copied()
            .collect();
        printed_script(&work, &args, b"")
    };
    // `lines` drops the carriage return that Windows writes, and the reason of
    // the two files whose reason is a text of the host.
    let lines = |output: &std::process::Output| -> Vec<String> {
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(|line| {
                let host = [
                    "docs/folder.md: not readable: ",
                    "docs/latin.md: not readable: ",
                ];
                host.iter()
                    .find(|start| line.starts_with(**start))
                    .map_or(line, |start| start)
                    .to_string()
            })
            .collect()
    };
    let Some(some) = check(&["docs/skipped/**"]) else {
        return;
    };
    let (code, said) = status(&some);
    assert_eq!(code, Some(1), "an error fails the script\n{said}");
    assert_eq!(
        lines(&some),
        [
            "docs/bool.md: not readable: KeyError: 'nope'",
            "docs/broken.md: not readable: YAMLError: mapping values",
            "docs/crlf.md: (root): one: status: crlf",
            "docs/deep/er/deep.md: (root): one: status: deep",
            "docs/folder.md: not readable: ",
            "docs/int.md: not readable: IndexError: string index out of range",
            "docs/latin.md: not readable: ",
            "docs/mark.md: (root): one: status: mark",
            "docs/sub/nested.md: relations/0: two: status: located",
            "docs/timestamp.md: not readable: AttributeError: no group",
            "docs/twice.md: (root): one: status: twice",
            "docs/twice.md: (root): again",
            "docs/unbuilt.md: not readable: ValueError: month must be in 1..12",
            "more/second.md: (root): one: status: second",
            "12 files, 14 errors",
        ],
        "{said}"
    );

    let none = check(&["docs/[!c]*", "docs/crlf.md", "more/*"]).expect("python3 ran a moment ago");
    let (code, said) = status(&none);
    assert_eq!(code, Some(0), "no error passes the script\n{said}");
    assert_eq!(lines(&none), ["1 files, 0 errors"], "{said}");
}
