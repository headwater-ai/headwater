// SPDX-License-Identifier: Apache-2.0
//! [#1968](https://github.com/headwater-ai/headwater/issues/1968): `headwater
//! explain` answers for a code file by naming the documents that govern it.
//!
//! Before this file, `explain` answered only for a census row or an
//! identifier, so `headwater explain engine/crates/cli/tests/linear_scale.rs`
//! said the file was "outside every corpus root" even though a document
//! governs it. The graph already knew the answer: the MCP
//! `governing_docs_for_path` tool reads it from the same edges. The cases
//! below hold the new answer and the places where the old refusal has to stay
//! word for word, because `.claude/hooks/write.sh` reads the refusal for a
//! document that is not written yet and `show` prints only a document's bytes.
//!
//! [#2716](https://github.com/headwater-ai/headwater/issues/2716): a path that
//! a document names exactly and that holds nothing now is answered too, and
//! the text says that nothing is there.
//!
//! `docs/interfaces/headwater-explain.md` is the contract these cases hold.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("the directory is there");
    for entry in std::fs::read_dir(from).expect("the fixture directory reads") {
        let entry = entry.expect("the entry reads");
        let target = to.join(entry.file_name());
        match entry.file_type().expect("the file type reads").is_dir() {
            true => copy(&entry.path(), &target),
            false => {
                std::fs::copy(entry.path(), &target).expect("the fixture copies");
            }
        }
    }
}

/// A scratch repository over this repository's own taxonomy source, the
/// shape `classify.rs` builds, with one interface contract whose `governs`
/// edge holds `governs`, and the source files this case names.
struct Root {
    at: PathBuf,
}

impl Root {
    /// `label` names the case, because cargo runs the cases of one target as
    /// threads of one process, and a directory keyed on the process alone is
    /// one that a second case removes while the first reads it.
    fn new(label: &str, governs: &str) -> Root {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-explain-code-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the root is made");
        let repository = repository();
        copy(
            &repository.join("taxonomy-source/headwater-standard"),
            &at.join(".headwater/packages/headwater-standard"),
        );
        repoint_bundles(&at.join(".headwater/packages/headwater-standard"));
        copy(
            &repository.join("docs/taxonomies"),
            &at.join("docs/taxonomies"),
        );
        for name in ["taxonomy.yml", "overlay.yml"] {
            std::fs::copy(
                repository.join(".headwater").join(name),
                at.join(".headwater").join(name),
            )
            .expect("the declaration copies");
        }
        std::fs::create_dir_all(at.join("docs/interfaces")).expect("the shelf is made");
        std::fs::write(
            at.join("docs/interfaces/thing.md"),
            format!(
                "---\nid: HW-IFACE-thing\nstatus: current\nstatus_since: 2026-11-23\n\
                 summary: \"A fixture contract that governs one source file.\"\n\
                 last_verified: 2026-11-23\ntitle: \"thing\"\nrelations:\n  governs:\n    - {governs}\n---\n\n\
                 # thing\n\nA fixture contract for #1968.\n"
            ),
        )
        .expect("the contract writes");
        std::fs::create_dir_all(at.join("src")).expect("the source directory is made");
        std::fs::write(at.join("src/lib.rs"), "// governed\n").expect("the source writes");
        std::fs::write(at.join("src/other.rs"), "// not governed\n").expect("the source writes");

        let root = Root { at };
        let resolved = root.run(&["taxonomy", "resolve"]);
        assert_eq!(
            resolved.code,
            Some(0),
            "the fixture resolves\n{}{}",
            resolved.out,
            resolved.err
        );
        root
    }

    fn run(&self, arguments: &[&str]) -> Ran {
        let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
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

    /// The answer of the MCP tool `tool` to one call, as the one line of JSON
    /// the server writes. `argument` is the name of the tool's one argument.
    fn call(&self, tool: &str, argument: &str, value: &str) -> String {
        // An absolute path on Windows holds `\`, which JSON escapes.
        let value = value.replace('\\', "\\\\").replace('"', "\\\"");
        let input = format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{{}}}}\n\
             {{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":\
             {{\"name\":\"{tool}\",\"arguments\":{{\"{argument}\":\"{value}\"}}}}}}\n"
        );
        let mut child = Command::new(env!("CARGO_BIN_EXE_headwater"))
            .args(["mcp", "--now", "2026-11-23", "--root"])
            .arg(&self.at)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("the binary runs");
        child
            .stdin
            .take()
            .expect("the standard input is piped")
            .write_all(input.as_bytes())
            .expect("the requests write");
        let served = child.wait_with_output().expect("the server ends");
        let stdout = String::from_utf8_lossy(&served.stdout).into_owned();
        stdout
            .lines()
            .find(|line| line.contains("\"id\":2,"))
            .unwrap_or_else(|| panic!("the server answers the call\n{stdout}"))
            .to_string()
    }

    /// The text block of the MCP `explain` tool for `target`, decoded (#2063).
    fn told(&self, target: &str) -> String {
        let line = self.call("explain", "target", target);
        let loaded = headwater_yaml::load(&line).expect("the answer is JSON");
        let member = |value: &headwater_yaml::Value, key: &str| {
            value
                .as_map()
                .and_then(|map| map.get(key))
                .map(|found| found.value.clone())
                .unwrap_or_else(|| panic!("the answer carries `{key}`\n{line}"))
        };
        let result = member(&loaded.value, "result");
        let content = member(&result, "content");
        let blocks = content.as_seq().expect("the content is a list");
        assert_eq!(blocks.len(), 1, "a read answers with one block\n{line}");
        member(&blocks[0].value, "text")
            .as_scalar()
            .expect("the text is a string")
            .text
            .clone()
    }

    /// The `structuredContent` of the MCP `governing_docs_for_path` tool for
    /// `path`, as the one line of JSON the server writes.
    fn served(&self, path: &str) -> String {
        let line = self.call("governing_docs_for_path", "path", path);
        let structured = line
            .split("\"structuredContent\":")
            .nth(1)
            .unwrap_or_else(|| panic!("the answer carries structuredContent\n{line}"));
        // The structured member is an object, and `_meta`, which names the
        // walk behind every read answer (#2195), is the one member after it.
        structured
            .split_once(",\"_meta\":")
            .map(|(object, _)| object)
            .unwrap_or_else(|| panic!("the answer names its walk in `_meta`\n{line}"))
            .to_string()
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

#[derive(Debug)]
struct Ran {
    code: Option<i32>,
    out: String,
    err: String,
}

/// The JSON the verb writes, indented, as the one line the server writes:
/// every space and newline outside a string goes.
fn compact(pretty: &str) -> String {
    let mut out = String::new();
    let mut quoted = false;
    let mut escaped = false;
    for character in pretty.chars() {
        match (quoted, escaped, character) {
            (true, true, _) => escaped = false,
            (true, false, '\\') => escaped = true,
            (_, false, '"') => quoted = !quoted,
            (false, _, ' ' | '\n') => continue,
            _ => {}
        }
        out.push(character);
    }
    out
}

const REFUSED: &str = "is outside every corpus root this repository declares";

/// The decisive case. One document governs `src/lib.rs`, the file is on the
/// tree, and `explain` names the document by path and identifier. Before
/// #1968 the verb refused it with exit 1 as outside every corpus root.
#[test]
fn a_code_file_that_a_document_governs_is_explained_by_naming_that_document() {
    let root = Root::new("decisive", "src/lib.rs");
    let explained = root.run(&["explain", "src/lib.rs"]);
    assert_eq!(
        explained.code,
        Some(0),
        "a governed code file: {explained:?}"
    );
    assert!(
        explained.out.starts_with("src/lib.rs\n"),
        "the answer opens on the path: {explained:?}"
    );
    assert!(
        explained
            .out
            .contains("governed by docs/interfaces/thing.md (thing) — A fixture contract"),
        "the answer names the governing document as `route` points at it: {explained:?}"
    );
    assert!(
        explained.out.contains("    HW-IFACE-thing\n"),
        "the answer names the identifier: {explained:?}"
    );
    assert_eq!(
        explained.err, "",
        "nothing on standard error: {explained:?}"
    );
}

/// `--json` writes the object the MCP `governing_docs_for_path` tool carries
/// as its `structuredContent`, with the one pointer, and `--paths-at-most`
/// changes nothing in it.
#[test]
fn the_json_answer_for_a_code_file_is_the_structured_content_of_the_mcp_tool() {
    let root = Root::new("json", "src/lib.rs");
    let explained = root.run(&["explain", "src/lib.rs", "--json"]);
    assert_eq!(
        explained.code,
        Some(0),
        "a governed code file: {explained:?}"
    );
    assert!(
        explained.out.starts_with("{\n  \"pointers\": [\n"),
        "the answer is the pointers object: {explained:?}"
    );
    assert_eq!(
        explained.out.matches("\"path\":").count(),
        1,
        "one pointer: {explained:?}"
    );
    assert!(
        !explained.out.contains("\"related\""),
        "no `related` member, so the edit hook reads no governing document from it: {explained:?}"
    );
    assert_eq!(
        compact(&explained.out),
        root.served("src/lib.rs"),
        "the verb and the MCP tool write one value"
    );
    let bounded = root.run(&["explain", "src/lib.rs", "--json", "--paths-at-most", "1"]);
    assert_eq!(bounded.code, Some(0), "the bound is accepted: {bounded:?}");
    assert_eq!(bounded.out, explained.out, "the bound changes nothing here");
}

/// A file on the tree that no governing edge reaches keeps its refusal word
/// for word.
#[test]
fn a_code_file_that_nothing_governs_keeps_its_refusal() {
    let root = Root::new("ungoverned", "src/lib.rs");
    let explained = root.run(&["explain", "src/other.rs"]);
    assert_eq!(explained.code, Some(1), "an ungoverned file: {explained:?}");
    assert_eq!(
        explained.out, "",
        "nothing on standard output: {explained:?}"
    );
    assert_eq!(
        explained.err.trim_end(),
        format!("headwater: `src/other.rs` {REFUSED}"),
        "the refusal is unchanged: {explained:?}"
    );
}

/// A pattern reaches a path with no file behind it, and the path keeps its
/// refusal: `.claude/hooks/write.sh` reads the refusal for a path that does
/// not exist yet, and a pattern over a shelf must not change what it reads.
#[test]
fn a_path_with_no_file_keeps_its_refusal_even_where_a_pattern_reaches_it() {
    let root = Root::new("missing", "src/**");
    let governed = root.run(&["explain", "src/lib.rs"]);
    assert_eq!(governed.code, Some(0), "the pattern binds: {governed:?}");
    let explained = root.run(&["explain", "src/missing.rs"]);
    assert_eq!(
        explained.code,
        Some(1),
        "a path with no file: {explained:?}"
    );
    assert_eq!(
        explained.out, "",
        "nothing on standard output: {explained:?}"
    );
    assert!(
        explained
            .err
            .contains(&format!("`src/missing.rs` {REFUSED}")),
        "the refusal is unchanged: {explained:?}"
    );
}

/// The path forms a shell or an editor writes find the code file that
/// `src/lib.rs` finds (#1227), and a link inside the root answers for the file
/// at its end as the MCP tool does (#1433). A directory that a pattern reaches
/// is not a file, and keeps its refusal.
#[cfg(unix)]
#[test]
fn a_code_file_is_found_by_each_spelling_of_its_path_and_through_a_link() {
    let root = Root::new("spellings", "src/lib.rs");
    std::os::unix::fs::symlink("lib.rs", root.at.join("src/link.rs")).expect("the link is made");
    let absolute = root.at.join("src/lib.rs").display().to_string();
    for target in [
        "./src/lib.rs",
        "src/../src/lib.rs",
        absolute.as_str(),
        "src/link.rs",
    ] {
        let explained = root.run(&["explain", target]);
        assert_eq!(explained.code, Some(0), "{target}: {explained:?}");
        assert!(
            explained
                .out
                .contains("governed by docs/interfaces/thing.md"),
            "{target} names the governing document: {explained:?}"
        );
    }
    let pattern = Root::new("directory", "src/**");
    let explained = pattern.run(&["explain", "src"]);
    assert_eq!(explained.code, Some(1), "a directory: {explained:?}");
    assert_eq!(
        explained.out, "",
        "nothing on standard output: {explained:?}"
    );
}

/// A link that a document governs by its own path is found by each spelling
/// of that path, and not only by the file at its end: the normalized path is
/// what the edges are matched against.
#[cfg(unix)]
#[test]
fn a_governed_link_is_matched_on_its_normalized_path() {
    let root = Root::new("governed-link", "src/link.rs");
    std::os::unix::fs::symlink("other.rs", root.at.join("src/link.rs")).expect("the link is made");
    for target in ["src/link.rs", "./src/link.rs"] {
        let explained = root.run(&["explain", target]);
        assert_eq!(explained.code, Some(0), "{target}: {explained:?}");
        assert!(
            explained
                .out
                .contains("governed by docs/interfaces/thing.md"),
            "{target} names the governing document: {explained:?}"
        );
    }
}

/// A pattern can reach both a link and the file at its end. The document that
/// governs both is named once, because the union of #1433 drops a document it
/// already holds.
#[cfg(unix)]
#[test]
fn a_document_that_governs_a_link_and_its_target_is_named_once() {
    let root = Root::new("link-and-target", "src/*.rs");
    std::os::unix::fs::symlink("other.rs", root.at.join("src/link.rs")).expect("the link is made");
    let explained = root.run(&["explain", "src/link.rs"]);
    assert_eq!(explained.code, Some(0), "a governed link: {explained:?}");
    assert_eq!(
        explained
            .out
            .matches("governed by docs/interfaces/thing.md")
            .count(),
        1,
        "one line for the one document: {explained:?}"
    );
}

/// A document is a census row, and a pattern that governs it does not turn it
/// into a code file: `explain` still prints its derivation.
#[test]
fn a_document_that_a_pattern_governs_is_still_explained_as_a_document() {
    let root = Root::new("governed-document", "docs/**");
    let explained = root.run(&["explain", "docs/interfaces/thing.md"]);
    assert_eq!(explained.code, Some(0), "a document: {explained:?}");
    assert!(
        explained.out.contains("  kind interface_contract\n"),
        "the derivation, not the governing list: {explained:?}"
    );
    assert!(
        !explained.out.contains("governed by"),
        "no governing list: {explained:?}"
    );
}

/// `show` prints the bytes of a document, and a governed code file is not
/// one, so `show` refuses it in the sentence it always wrote.
#[test]
fn show_still_refuses_a_governed_code_file() {
    let root = Root::new("show", "src/lib.rs");
    let shown = root.run(&["show", "src/lib.rs"]);
    assert_eq!(shown.code, Some(1), "show on a code file: {shown:?}");
    assert_eq!(shown.out, "", "nothing on standard output: {shown:?}");
    assert!(
        shown.err.contains(&format!("`src/lib.rs` {REFUSED}")),
        "the refusal is unchanged: {shown:?}"
    );
}

/// Repoint `contents.bundles` in a scratch copy of the authored manifest, as
/// `classify.rs` does and for its reason: the scalar is relative to the
/// package directory, which [`headwater_resolve::package::PACKAGES`] places.
fn repoint_bundles(package: &Path) {
    let up = "../".repeat(headwater_resolve::package::PACKAGES.split('/').count() + 1);
    let manifest = package.join(headwater_resolve::package::MANIFEST);
    let text = std::fs::read_to_string(&manifest).expect("the scratch manifest reads");
    let from = "  bundles: ../../docs/taxonomies";
    assert!(text.contains(from), "the authored manifest states `{from}`");
    let to = format!("  bundles: {up}docs/taxonomies");
    std::fs::write(&manifest, text.replace(from, &to)).expect("the scratch manifest writes");
}

/// A census row that is not a document is answered as a code file is, when a
/// governing edge reaches it (#2498). Before this, `explain` printed the
/// row's derivation, `not a Markdown file`, and named no governing document.
fn diagram(root: &Root) {
    std::fs::create_dir_all(root.at.join("docs/assets")).expect("the directory is made");
    std::fs::write(root.at.join("docs/assets/diagram.json"), "{}\n").expect("the file writes");
}

/// The answer that names `docs/interfaces/thing.md` for `path`.
fn assert_governed(explained: &Ran, path: &str) {
    assert_eq!(explained.code, Some(0), "a governed row: {explained:?}");
    assert!(
        explained.out.starts_with(&format!("{path}\n")),
        "the answer opens on the path: {explained:?}"
    );
    assert!(
        explained
            .out
            .contains("governed by docs/interfaces/thing.md (thing) — A fixture contract"),
        "the answer names the governing document: {explained:?}"
    );
    assert!(
        explained.out.contains("    HW-IFACE-thing\n"),
        "the answer names the identifier: {explained:?}"
    );
    assert!(
        !explained.out.contains("not a Markdown file") && !explained.out.contains("excluded"),
        "the answer carries no derivation: {explained:?}"
    );
    assert_eq!(
        explained.err, "",
        "nothing on standard error: {explained:?}"
    );
}

#[test]
fn a_non_markdown_file_in_the_corpus_that_a_document_governs_is_explained_by_naming_that_document()
{
    let root = Root::new("not-markdown", "docs/assets/diagram.json");
    diagram(&root);
    assert_governed(
        &root.run(&["explain", "docs/assets/diagram.json"]),
        "docs/assets/diagram.json",
    );
    // A retried spelling of the path is the same row, and gets the same answer.
    assert_governed(
        &root.run(&["explain", "./docs/assets/diagram.json"]),
        "docs/assets/diagram.json",
    );
}

/// The instance the issue names: an excluded row, `bundle.yml`, which three
/// decision records of this repository govern.
#[test]
fn an_excluded_file_that_a_document_governs_is_explained_by_naming_that_document() {
    let path = "docs/taxonomies/decision-record/bundle.yml";
    let root = Root::new("excluded", path);
    assert_governed(&root.run(&["explain", path]), path);
}

#[test]
fn the_json_answer_for_a_governed_non_markdown_row_is_the_structured_content_of_the_mcp_tool() {
    let root = Root::new("not-markdown-json", "docs/assets/diagram.json");
    diagram(&root);
    let explained = root.run(&["explain", "docs/assets/diagram.json", "--json"]);
    assert_eq!(explained.code, Some(0), "a governed row: {explained:?}");
    assert!(
        explained.out.starts_with("{\n  \"pointers\": [\n"),
        "the answer is the pointers object: {explained:?}"
    );
    assert_eq!(
        compact(&explained.out),
        root.served("docs/assets/diagram.json"),
        "the verb and the MCP tool write one value"
    );
}

/// A row that no governing edge reaches keeps its derivation.
#[test]
fn a_non_markdown_file_that_no_document_governs_keeps_its_derivation() {
    let root = Root::new("not-markdown-ungoverned", "src/lib.rs");
    diagram(&root);
    let explained = root.run(&["explain", "docs/assets/diagram.json"]);
    assert_eq!(explained.code, Some(0), "an untyped row: {explained:?}");
    assert!(
        explained.out.contains("not a Markdown file"),
        "the derivation stays: {explained:?}"
    );
    assert!(
        !explained.out.contains("governed by"),
        "no governing document: {explained:?}"
    );
}

/// `show` prints a row's bytes, and never the code-file answer, so a governed
/// row that is not a document keeps the answer `show` gave it before #2498.
#[test]
fn show_does_not_answer_a_governed_non_markdown_row_with_its_governing_documents() {
    let root = Root::new("not-markdown-show", "docs/assets/diagram.json");
    diagram(&root);
    let shown = root.run(&["show", "docs/assets/diagram.json"]);
    assert_eq!(shown.code, Some(0), "show prints the row: {shown:?}");
    assert_eq!(shown.out, "{}\n", "show prints the file's bytes: {shown:?}");
}

/// An untyped Markdown row keeps its derivation even where a governing edge
/// reaches it, because the derivation carries the remedy: the front matter it
/// lacks (#2498).
#[test]
fn an_untyped_markdown_file_that_a_document_governs_keeps_its_derivation() {
    let root = Root::new("untyped-markdown", "docs/assets/note.md");
    std::fs::create_dir_all(root.at.join("docs/assets")).expect("the directory is made");
    std::fs::write(root.at.join("docs/assets/note.md"), "# A note\n").expect("the file writes");
    let explained = root.run(&["explain", "docs/assets/note.md"]);
    assert_eq!(explained.code, Some(0), "an untyped row: {explained:?}");
    assert!(
        explained.out.contains("no kind"),
        "the derivation stays: {explained:?}"
    );
    assert!(
        !explained.out.contains("governed by"),
        "no governing document: {explained:?}"
    );
}

/// The line of the text answer that says the path holds nothing (#2716).
const GONE: &str = "  nothing is at this path now, and a document still names it\n";

/// A file that a document names exactly is gone. `explain` names the document
/// and says that nothing is there, for each spelling of the path. Before
/// #2716 it said that the path is outside every corpus root.
#[test]
fn a_gone_file_that_a_document_names_exactly_is_explained_by_naming_that_document() {
    let root = Root::new("gone", "src/lib.rs");
    let there = root.run(&["explain", "src/lib.rs"]);
    assert_governed(&there, "src/lib.rs");
    assert!(!there.out.contains(GONE), "the file is there: {there:?}");
    std::fs::remove_file(root.at.join("src/lib.rs")).expect("the file goes");
    for target in ["src/lib.rs", "./src/lib.rs"] {
        let explained = root.run(&["explain", target]);
        assert_governed(&explained, "src/lib.rs");
        assert!(
            explained
                .out
                .starts_with(&format!("src/lib.rs\n{GONE}  governed by ")),
            "the line is between the path and the documents: {explained:?}"
        );
    }
    let json = root.run(&["explain", "src/lib.rs", "--json"]);
    assert_eq!(json.code, Some(0), "{json:?}");
    assert_eq!(json.out.matches("\"path\":").count(), 1, "{json:?}");
    assert_eq!(
        compact(&json.out),
        root.served("src/lib.rs"),
        "the verb and the MCP tool write one value"
    );
    let shown = root.run(&["show", "src/lib.rs"]);
    assert_eq!(shown.code, Some(1), "show has no bytes: {shown:?}");
    assert!(
        shown.err.contains(&format!("`src/lib.rs` {REFUSED}")),
        "the refusal of `show` is unchanged: {shown:?}"
    );
    // A directory at the path is something at the path, and no file.
    std::fs::create_dir(root.at.join("src/lib.rs")).expect("the directory is made");
    let explained = root.run(&["explain", "src/lib.rs"]);
    assert_eq!(explained.code, Some(1), "a directory: {explained:?}");
}

/// A path that is no document of the corpus gets the same answer: a file that
/// is not Markdown under the corpus root, a Markdown path that an exclusion
/// matches, and a Markdown path outside every corpus root.
#[test]
fn a_gone_path_that_is_no_document_of_the_corpus_is_answered_too() {
    for (label, path) in [
        ("gone-not-markdown", "docs/assets/diagram.json"),
        (
            "gone-excluded",
            "docs/taxonomies/decision-record/templates/gone.md",
        ),
        ("gone-outside", "notes/gone.md"),
    ] {
        let root = Root::new(label, path);
        let explained = root.run(&["explain", path]);
        assert_governed(&explained, path);
        assert!(explained.out.contains(GONE), "{explained:?}");
    }
}

/// A link that leads nowhere is something at the path, and a file in a
/// directory that this process cannot read may be there, so the verb does not
/// say that nothing is. Both keep the refusal, though a document names each
/// one exactly.
#[cfg(unix)]
#[test]
fn a_dangling_link_and_an_unreadable_path_are_not_answered_as_gone() {
    use std::os::unix::fs::PermissionsExt;
    let refused = |root: &Root, path: &str| {
        let explained = root.run(&["explain", path]);
        assert_eq!(explained.code, Some(1), "{path}: {explained:?}");
        assert_eq!(explained.out, "", "{path}: {explained:?}");
        assert!(
            explained.err.contains(&format!("`{path}` {REFUSED}")),
            "{path}: {explained:?}"
        );
    };
    let root = Root::new("dangling", "src/link.rs");
    std::os::unix::fs::symlink("nowhere.rs", root.at.join("src/link.rs")).expect("the link");
    refused(&root, "src/link.rs");

    let root = Root::new("locked", "src/locked/x.rs");
    let locked = root.at.join("src/locked");
    std::fs::create_dir(&locked).expect("the directory");
    std::fs::write(locked.join("x.rs"), "// there\n").expect("the file");
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).expect("the mode");
    // A process that no mode stops, such as root, reads the file.
    let stopped = std::fs::metadata(locked.join("x.rs")).is_err();
    if stopped {
        refused(&root, "src/locked/x.rs");
    }
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).expect("the mode");

    // A file where the path needs a directory leaves nothing at the path.
    let root = Root::new("under-a-file", "src/lib.rs/x.rs");
    let explained = root.run(&["explain", "src/lib.rs/x.rs"]);
    assert_governed(&explained, "src/lib.rs/x.rs");
    assert!(explained.out.contains(GONE), "{explained:?}");
}

/// The write hook refuses a raw write of a new document while standard error
/// holds this sentence, so a document path that nobody wrote keeps the
/// refusal and the exit status, also where a document names it exactly.
#[test]
fn a_document_path_that_nobody_wrote_keeps_its_refusal_where_a_document_names_it() {
    let path = "docs/interfaces/unwritten.md";
    let root = Root::new("gone-document", path);
    let explained = root.run(&["explain", path]);
    assert_eq!(explained.code, Some(1), "{explained:?}");
    assert_eq!(explained.out, "", "{explained:?}");
    assert_eq!(
        explained.err.trim_end(),
        format!("headwater: `{path}` is a path of this corpus, with no document written there yet"),
        "{explained:?}"
    );
    let routed = root.run(&["route", "--path", path]);
    assert!(
        routed.out.contains("docs/interfaces/thing.md"),
        "`route` names the document for it: {routed:?}"
    );
}

/// Assert that the verb answers `target` as a code file, and that the MCP
/// `explain` tool over the same root answers the same bytes (#2063).
fn assert_told_as_explained(root: &Root, target: &str) {
    let explained = root.run(&["explain", target]);
    assert_eq!(explained.code, Some(0), "{target}: {explained:?}");
    assert!(
        explained
            .out
            .contains("  governed by docs/interfaces/thing.md"),
        "{target} is answered as a code file: {explained:?}"
    );
    assert_eq!(
        root.told(target),
        explained.out,
        "{target}: the MCP `explain` tool and the verb write one answer"
    );
}

/// The decisive case of [#2063](https://github.com/headwater-ai/headwater/issues/2063).
/// The MCP `explain` tool answers a governed code file with the bytes that the
/// verb prints, for each spelling of its path. Before #2063 the tool said that
/// the file "is not a document of this corpus".
#[test]
fn the_mcp_explain_tool_answers_a_governed_code_file_as_the_verb_does() {
    let root = Root::new("told", "src/lib.rs");
    let absolute = root.at.join("src/lib.rs").display().to_string();
    for target in [
        "src/lib.rs",
        "./src/lib.rs",
        "src/../src/lib.rs",
        absolute.as_str(),
    ] {
        assert_told_as_explained(&root, target);
    }
}

/// A census row that is not a document, by its path and by another spelling of
/// it: a file that is not Markdown, and a file that an exclusion matches.
#[test]
fn the_mcp_explain_tool_answers_a_governed_row_that_is_no_document_as_the_verb_does() {
    let root = Root::new("told-not-markdown", "docs/assets/diagram.json");
    diagram(&root);
    assert_told_as_explained(&root, "docs/assets/diagram.json");
    assert_told_as_explained(&root, "./docs/assets/diagram.json");

    let excluded = "docs/taxonomies/decision-record/bundle.yml";
    let root = Root::new("told-excluded", excluded);
    assert_told_as_explained(&root, excluded);
}

/// A path that a document names exactly and that holds nothing now.
#[test]
fn the_mcp_explain_tool_answers_a_gone_path_as_the_verb_does() {
    let root = Root::new("told-gone", "src/lib.rs");
    std::fs::remove_file(root.at.join("src/lib.rs")).expect("the file goes");
    for target in ["src/lib.rs", "./src/lib.rs"] {
        assert_told_as_explained(&root, target);
        let told = root.told(target);
        assert!(told.contains(GONE), "{target} is gone: {told}");
    }
}

/// A link inside the root is answered for the file at its end.
#[cfg(unix)]
#[test]
fn the_mcp_explain_tool_answers_a_link_to_a_governed_file_as_the_verb_does() {
    let root = Root::new("told-link", "src/lib.rs");
    std::os::unix::fs::symlink("lib.rs", root.at.join("src/link.rs")).expect("the link is made");
    assert_told_as_explained(&root, "src/link.rs");
}

/// A target shaped like an identifier is never read as a path, by the verb or
/// by the tool, though a governed file has that name. `./` makes it a path.
#[test]
fn the_mcp_explain_tool_reads_an_identifier_shape_as_the_verb_does() {
    let name = "HW-DR-9999-made-up.rs";
    let root = Root::new("told-shape", name);
    std::fs::write(root.at.join(name), "// governed\n").expect("the source writes");
    let explained = root.run(&["explain", name]);
    assert_eq!(explained.code, Some(1), "an identifier: {explained:?}");
    assert!(
        explained.err.contains("is shaped like an identifier"),
        "the verb reads an identifier: {explained:?}"
    );
    assert_eq!(
        root.told(name),
        format!("{name} is not a document of this corpus\n")
    );
    assert_told_as_explained(&root, &format!("./{name}"));
}

/// The refusals of the tool stay word for word: a file that nothing governs,
/// a path with no file that only a pattern reaches, a document path that
/// nobody wrote, and a directory. A governing document keeps its document
/// answer, and so does a row that is no document and that nothing governs.
#[test]
fn the_mcp_explain_tool_keeps_its_other_answers() {
    let refused = |root: &Root, target: &str| {
        assert_eq!(
            root.told(target),
            format!("{target} is not a document of this corpus\n")
        );
        let explained = root.run(&["explain", target]);
        assert_eq!(explained.code, Some(1), "{target}: {explained:?}");
    };
    let root = Root::new("told-controls", "src/lib.rs");
    diagram(&root);
    refused(&root, "src/other.rs");
    assert!(
        root.told("../outside.rs")
            .contains("is outside this repository"),
        "a path outside the repository keeps its refusal"
    );
    let document = root.told("docs/interfaces/thing.md");
    assert!(
        document.starts_with("docs/interfaces/thing.md") && !document.contains("governed by"),
        "a document keeps its document answer: {document}"
    );
    let row = root.told("docs/assets/diagram.json");
    assert!(
        row.contains("not a Markdown file") && !row.contains("governed by"),
        "a row that nothing governs keeps its derivation: {row}"
    );

    let pattern = Root::new("told-pattern", "src/**");
    assert_told_as_explained(&pattern, "src/lib.rs");
    refused(&pattern, "src/missing.rs");
    refused(&pattern, "src");

    let unwritten = "docs/interfaces/unwritten.md";
    refused(&Root::new("told-unwritten", unwritten), unwritten);
}

/// A governed named pipe is not a file. The tool refuses it and does not open
/// it: a read of a pipe that nobody writes to would never end.
#[cfg(unix)]
#[test]
fn the_mcp_explain_tool_refuses_a_governed_named_pipe() {
    let root = Root::new("told-pipe", "src/pipe.rs");
    let made = Command::new("mkfifo")
        .arg(root.at.join("src/pipe.rs"))
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "the pipe is made");
    assert_eq!(
        root.told("src/pipe.rs"),
        "src/pipe.rs is not a document of this corpus\n"
    );
}

/// A path that leaves the repository through a link is outside it, though a
/// document governs the path by name and a file is at its end.
#[cfg(unix)]
#[test]
fn the_mcp_explain_tool_refuses_a_governed_link_out_of_the_repository() {
    let root = Root::new("told-out", "src/out.rs");
    std::os::unix::fs::symlink(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"),
        root.at.join("src/out.rs"),
    )
    .expect("the link is made");
    let sentence = "`src/out.rs` is outside this repository, or is not a path it can read";
    let explained = root.run(&["explain", "src/out.rs"]);
    assert_eq!(explained.code, Some(1), "{explained:?}");
    assert_eq!(explained.err.trim_end(), format!("headwater: {sentence}"));
    assert_eq!(root.told("src/out.rs"), format!("{sentence}\n"));
}

/// An untyped Markdown row keeps its derivation in the tool as in the verb,
/// though a governing edge reaches it, because a row is looked up first.
#[test]
fn the_mcp_explain_tool_keeps_the_derivation_of_a_governed_untyped_markdown_row() {
    let root = Root::new("told-untyped", "docs/assets/note.md");
    std::fs::create_dir_all(root.at.join("docs/assets")).expect("the directory is made");
    std::fs::write(root.at.join("docs/assets/note.md"), "# A note\n").expect("the file writes");
    for target in ["docs/assets/note.md", "./docs/assets/note.md"] {
        let told = root.told(target);
        assert!(
            told.contains("no kind") && !told.contains("governed by"),
            "{target} keeps its derivation: {told}"
        );
    }
}
