// SPDX-License-Identifier: Apache-2.0
//! The generated-file marker: one wording, one predicate, two readers.
//!
//! [The `headwater generate` contract](../../../../docs/interfaces/headwater-generate.md#description)
//! asks a projection to carry a marker so that the engine "refuses to
//! overwrite a file that lacks the generated-file marker". That sentence names
//! one reader, the writer of a file. There is a second one, and it is the
//! census: a generated file that lands inside the corpus root is walked like any
//! other file, and the marker is what tells the walk that this engine wrote it.
//!
//! The two readers sit on opposite sides of the engine. `headwater-generate`
//! depends on `headwater-census`, so the census cannot depend on the generator,
//! and a copy of the rule in each crate is the drift that
//! [principle 2](../../../../docs/spec/vision-and-scope.md#design-principles)
//! rules against: the writer and the reader would then disagree about which
//! files this engine wrote, and the disagreement would show up as a generated
//! file reported against contracts it was never held to. So the rule lives
//! here, below both, in the way `headwater-hash` holds one digest for three
//! components that must not disagree about it.
//!
//! # What the marker is, and what it is not
//!
//! It is a **claim** that this engine wrote the file. It is not proof, because
//! anything can write the line. [`kind_named`] therefore reports what the marker
//! says rather than what is true, and nothing here validates the name against a
//! declared projection kind — this crate does not know the kinds.
//!
//! Testing the claim needs the plan, so it happens in the generator:
//! `headwater generate --check` holds every marked file inside the corpus root
//! against the declaration that writes it, and reports a marked file that no
//! declaration claims. That test is what keeps the marker from becoming a line
//! an author can add to exempt a document from every check.
//!
//! # Where the marker sits is the format's business
//!
//! A commented format carries it on the first line. JSON has no comment, so a
//! JSON output carries the same sentence in a top-level member.
//! [`carries_marker`] reads whichever of the two a path admits.
//!
//! # A Markdown document with front matter has a member surface too
//!
//! The first line of such a file is `---`, and a comment above the block would
//! put the block on line 2, where no front-matter parser looks for it. So a
//! generated Markdown file that declares an identity carries the marker the way
//! JSON does: as a top-level member of the block, under the quoted key
//! [`MARKER`].
//!
//! The false-positive guard survives, because the member is read **inside the
//! block and nowhere else**. A document that quotes the marker in its prose is
//! an authored document, and this repository's own specification is one. The
//! bounded region is what keeps the two apart, and it is the same bound the
//! first-line rule uses for a file with no block.

/// The word that marks a file as this engine's output.
pub const MARKER: &str = "headwater:generated";

/// The comment syntax a path's format admits, which is where its marker goes.
enum Comment {
    /// Markdown, so an HTML comment.
    Html,
    /// YAML and anything else line-oriented.
    Hash,
    /// A format with no comment syntax. JSON is the one that reaches here.
    None,
}

fn comment_for(path: &str) -> Comment {
    match path.rsplit('.').next() {
        Some("md") | Some("markdown") => Comment::Html,
        // CSV has no comment syntax of its own. A `relation_view` writes its
        // marker as a first line that opens with `#`, which the readers that
        // take a comment character read as one, and HW-DR-0114 records why.
        Some("yml") | Some("yaml") | Some("toml") | Some("csv") => Comment::Hash,
        Some("json") => Comment::None,
        _ => Comment::Hash,
    }
}

/// What the marker says, without the word that names it and without the syntax
/// that carries it.
///
/// Held apart from [`marker`] because a format with no comment carries the same
/// sentence in a different place, and the two places name the marker
/// differently. A comment has one line, so [`MARKER`] has to be a word inside
/// it. A member has a key, so [`MARKER`] is the key and a value that repeated
/// it would say the word twice. One wording, two frames, and neither of them
/// holds a second copy of the other's part.
///
/// The kind arrives as a name rather than as a type, because this crate sits
/// below the crate that enumerates the kinds. The name is also what a reader of
/// the file sees, and what [`kind_named`] reads back out.
pub fn marker_text(kind: &str) -> String {
    format!(
        "{kind}. `headwater generate` writes this file, and `headwater generate --check` holds \
         it. Edit the corpus, not this file."
    )
}

/// What the marker says for a declared artifact that `headwater generate`
/// does not write and no gate compares.
///
/// A `graph_export` that its taxonomy declares `committed: false` is built by
/// `headwater export` at publish time, and neither `generate --check` nor
/// `export --check` reads it. [`marker_text`] would tell its reader that a
/// gate holds the file, and no gate does
/// ([#1343](https://github.com/headwater-ai/headwater/issues/1343)).
///
/// The kind stays the first word before the first period, because
/// [`kind_named`] reads it there, and `publish` recognizes its own earlier
/// output by that name before it overwrites the file.
pub fn published_marker_text(kind: &str) -> String {
    format!("{kind}. {BUILT_AT_PUBLISH}, and no gate compares it. Edit the corpus, not this file.")
}

/// The clause that opens a published marker after its kind, which
/// [`published_marker_text`] writes and [`built_at_publish`] reads. One
/// constant, so the writer and the reader cannot drift apart.
const BUILT_AT_PUBLISH: &str = "`headwater export` builds this file at publish time";

/// The marker as a front-matter member, for a generated Markdown document that
/// declares an identity.
///
/// The key is quoted because [`MARKER`] holds a colon, and an unquoted key that
/// holds one is a key that YAML reads as two. The value is quoted for the same
/// class of reason: [`marker_text`] holds a period and a backtick, and a plain
/// scalar that opens with neither is still a scalar nobody should have to
/// reason about.
pub fn marker_member(kind: &str) -> String {
    format!("\"{MARKER}\": \"{}\"", marker_text(kind))
}

/// The marker line for a kind at a path, or `None` when the format carries no
/// comment.
///
/// `None` is not a refusal. It says that the marker cannot be a line here, and
/// the emitter for that format carries [`marker_text`] structurally instead:
/// JSON reaches this arm, and the descriptor writes the sentence into a
/// top-level member. What matters to [`carries_marker`] is that the marker is
/// findable, and not which syntax holds it.
pub fn marker(kind: &str, path: &str) -> Option<String> {
    let body = format!("{MARKER} {}", marker_text(kind));
    match comment_for(path) {
        Comment::Html => Some(format!("<!-- {body} -->")),
        Comment::Hash => Some(format!("# {body}")),
        Comment::None => None,
    }
}

/// The marker line of a file that `headwater export` builds at publish time,
/// for a kind at a path, or `None` when the format carries no comment.
///
/// [`marker`] with [`published_marker_text`] in place of [`marker_text`]. A
/// `shelf_index` or a `site_nav` declared `committed: false` writes its full
/// list here (HW-DR-0154), and no gate compares that file, so the marker that
/// names a gate would be false in it.
pub fn published_marker(kind: &str, path: &str) -> Option<String> {
    let body = format!("{MARKER} {}", published_marker_text(kind));
    match comment_for(path) {
        Comment::Html => Some(format!("<!-- {body} -->")),
        Comment::Hash => Some(format!("# {body}")),
        Comment::None => None,
    }
}

/// Whether a file at a path marks itself as this engine's output.
///
/// Two rules, because the false positive the first one guards against exists in
/// only one of the two formats.
///
/// **A commented format: the first line, and nowhere else.** A document that
/// quotes the marker while discussing it is an authored document, and this
/// repository's own specification is exactly such a document. Reading the first
/// line alone is what keeps a run from overwriting it, and it is what keeps the
/// census from reporting [the engine architecture](../../../../docs/spec/engine-architecture.md) as a file this engine generated. The line has to
/// open with the comment syntax of the path's format, `<!--` for Markdown and
/// `#` otherwise, so a compact JSON object or another format's comment on the
/// first line is not a marker there.
///
/// **JSON: a top-level member, wherever it sits, of a text that is a JSON
/// object.** The first line that is not blank has to open with `{`. A Markdown
/// document's front matter holds the same member on a line of its own, and its
/// bytes at a `.json` path are not a JSON output, so they carry no marker
/// there ([#1513](https://github.com/headwater-ai/headwater/issues/1513)). A
/// JSON file is not prose, so
/// nothing in one discusses a marker, and the line rule would answer for the
/// brace that opens the object rather than for the file. The member is the
/// marker, and it is matched as a quoted key at the start of a line so that a
/// string somewhere in the document which happens to hold the word does not
/// count as one. A writer that prints JSON compactly puts the whole object on
/// one line, so the first line that opens the object is also read, for the
/// member in key position: after `{` or `,`, and followed by `:`. A string that
/// holds the quoted word escapes its quotes, so it is not in key position.
///
/// **Markdown, additionally: a member of the front-matter block.** The same
/// rule as JSON, bounded to the block, because a Markdown body is prose and a
/// member rule over the whole file would read a quoted marker in a fenced
/// example as this engine's own output.
pub fn carries_marker(path: &str, text: &str) -> bool {
    marker_line(path, text).is_some()
}

/// Whether a file at a path is in a format that a projection writes with a
/// marker, so that a reader has a reason to open it and look for one.
///
/// **The formats a projection may write, and no others.** A shelf index and a
/// section list are Markdown, a graph export and the corpus descriptor are
/// JSON, and the navigation file is YAML, or TOML where a declaration names a
/// `.toml` output. A declaration names its output path, and `marker` writes a
/// line for any extension, so the generator refuses an output at an extension
/// this does not admit. The census asks this before it reads a file that is not a
/// Markdown document, so a `graph_export` left inside the corpus root is read
/// and reported as an orphan (#1344), while an image or an archive stays
/// unread. `comment_for` is not the test, because its last arm answers for
/// every extension, and a test built on it would read every file.
///
/// The extension is matched exactly and in lower case, for the reason the
/// census gives about `.md`: a case-insensitive rule behaves differently on two
/// filesystems.
pub fn marks_format(path: &str) -> bool {
    std::path::Path::new(path)
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| MARKED_FORMATS.contains(&extension))
}

/// The extensions [`marks_format`] admits. The generator refuses a projection
/// declared at any other extension, so no projection writes a file that the
/// census does not open (#1344).
///
/// `csv` is here for a `relation_view` alone, and the generator refuses it on
/// every other kind (HW-DR-0114).
pub const MARKED_FORMATS: &[&str] = &["md", "markdown", "json", "yml", "yaml", "toml", "csv"];

/// Whether the marker at a path says that `headwater export` builds the file at
/// publish time, which is what [`published_marker_text`] writes.
///
/// The marker's own text after the kind is read, and nothing else in the file,
/// so a string value that quotes the clause is not a claim. A file this answers
/// true for is one `headwater generate` never writes, and the producer that
/// `headwater derived` names for it follows this answer
/// ([#1415](https://github.com/headwater-ai/headwater/issues/1415)).
pub fn built_at_publish(path: &str, text: &str) -> bool {
    marker_body(path, text)
        .and_then(|body| body.split_once('.'))
        .is_some_and(|(_, rest)| rest.trim_start().starts_with(BUILT_AT_PUBLISH))
}

/// The kind the marker at a path names, when it names one.
///
/// **What the file says about itself, and never what is true.** The marker is a
/// claim, this function reports the claim, and the caller that cares whether the
/// claim holds is the one holding the plan. A marked file whose name matches no
/// declared kind still reads back here, because the alternative is a census that
/// silently forgets a file said something.
///
/// `None` where the marker carries no name: a file whose first line is the bare
/// word, which is what a hand-written marker usually is.
pub fn kind_named(path: &str, text: &str) -> Option<String> {
    let after = marker_body(path, text)?;
    // The name runs to the first period, which is where `marker_text` ends it.
    let name = after.trim_start().split('.').next()?.trim();
    match name.is_empty() {
        true => None,
        false => Some(name.to_string()),
    }
}

/// The text the marker states, with the syntax that carries it taken off: the
/// value of the member, or the rest of the comment. [`kind_named`] reads the
/// kind from its start and [`built_at_publish`] reads the clause after it.
fn marker_body<'a>(path: &str, text: &'a str) -> Option<&'a str> {
    let line = marker_line(path, text)?;
    // The syntax that carries the marker comes off before the name is read.
    // A reader that skipped this step answers `-->` for a file whose first line
    // is the bare word, because the terminator is the next thing on the line
    // and it is not a period.
    // A member reads the same way wherever it sits, so the two formats that
    // admit one share the arm. What tells them apart is where `marker_line`
    // looked, and that is its business rather than this function's.
    let member = line.trim_start().starts_with(&quoted());
    let after = match comment_for(path) {
        // `"headwater:generated": "shelf_index. …` — step over the quote, the
        // colon and the quote that opens the value, then stop at the quote that
        // closes it.
        _ if member => line
            .split_once(&quoted())
            .map(|(_, rest)| rest.trim_start())?
            .strip_prefix(':')?
            .trim_start()
            .strip_prefix('"')?
            .split('"')
            .next()?,
        Comment::None => return None,
        Comment::Html => {
            let body = line.split_once(MARKER).map(|(_, rest)| rest)?.trim_end();
            body.strip_suffix("-->").unwrap_or(body)
        }
        Comment::Hash => line.split_once(MARKER).map(|(_, rest)| rest)?,
    };
    Some(after)
}

/// The line that carries the marker, by the rule the path's format admits.
///
/// The one place that decides what "carries a marker" means. [`carries_marker`]
/// asks whether there is such a line and [`kind_named`] reads it, so the
/// predicate and the reader cannot come to different answers about one file.
fn marker_line<'a>(path: &str, text: &'a str) -> Option<&'a str> {
    // A comment is a marker only in the syntax the path's format comments
    // with, so a compact JSON object or another format's comment on the first
    // line is not one (#1513).
    let first_comment = |opens: &str| {
        text.lines()
            .next()
            .filter(|line| line.trim_start().starts_with(opens) && line.contains(MARKER))
    };
    match comment_for(path) {
        // A member at the start of a line, or a member in key position on the
        // first line when that line opens the object, which is how a writer
        // that prints JSON compactly writes the whole file. Both only when the
        // text is a JSON object: a Markdown document's front matter holds the
        // same member on a line of its own, and at a `.json` path it is not a
        // JSON marker (#1513).
        Comment::None => {
            let first = text.lines().find(|line| !line.trim().is_empty())?;
            if !first.trim_start().starts_with('{') {
                return None;
            }
            text.lines()
                .find(|line| line.trim_start().starts_with(&quoted()))
                .map(str::trim_start)
                .or_else(|| member_in_key_position(first))
        }
        // The first line, and then the block. The two are disjoint: a first
        // line that carries the marker is a first line that is not `---`, so
        // such a file has no block for the second rule to read.
        Comment::Html => first_comment("<!--")
            .or_else(|| front_matter(text).find(|line| line.trim_start().starts_with(&quoted()))),
        Comment::Hash => first_comment("#"),
    }
}

/// The lines between the fences of a front-matter block, and none when the text
/// opens with no block.
///
/// The opening fence is the first line and nothing else, which is the rule
/// [`headwater_doc`] splits on. The block ends at the next fence, so a `---`
/// inside the body is out of reach whether or not the block was ever closed.
fn front_matter(text: &str) -> impl Iterator<Item = &str> {
    let mut lines = text.lines();
    let opened = lines.next() == Some("---");
    lines.take_while(|line| *line != "---").take(match opened {
        true => usize::MAX,
        false => 0,
    })
}

/// The rest of a line from the quoted marker key onward, where the marker is a key.
///
/// A key follows the `{` that opens an object or the `,` that ends a member,
/// with only whitespace between, and a `:` follows it. The same word inside a
/// string value is preceded by the `\` that escapes its quote, so it is never in
/// key position. This is a line rule and not a parse, for the reason
/// `Cargo.toml` gives: this crate has no dependencies.
fn member_in_key_position(line: &str) -> Option<&str> {
    let key = quoted();
    line.match_indices(&key)
        .find(|(at, _)| {
            line[..*at].trim_end().ends_with(['{', ','])
                && line[at + key.len()..].trim_start().starts_with(':')
        })
        .map(|(at, _)| &line[at..])
}

fn quoted() -> String {
    format!("\"{MARKER}\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_commented_format_carries_the_marker_on_the_first_line_and_nowhere_else() {
        let first = format!("<!-- {MARKER} shelf_index. -->\n\n# An index\n");
        assert!(carries_marker("docs/spec/README.md", &first));

        // The false positive this rule exists to stop: an authored document
        // that quotes the marker while discussing it. This repository's own
        // specification is such a document.
        let quoting = format!("---\ntitle: Spec 6\n---\n\nA projection carries `{MARKER}`.\n");
        assert!(!carries_marker(
            "docs/spec/engine-architecture.md",
            &quoting
        ));
    }

    #[test]
    fn json_carries_the_marker_as_a_member_wherever_it_sits() {
        let text =
            format!("{{\n  \"version\": \"1.0\",\n  \"{MARKER}\": \"corpus_descriptor. \"\n}}\n");
        assert!(carries_marker(".headwater/corpus.json", &text));

        // A string that holds the word is not a member that is the marker.
        let mentions = format!("{{\n  \"note\": \"we write {MARKER} here\"\n}}\n");
        assert!(!carries_marker(".headwater/corpus.json", &mentions));
    }

    #[test]
    fn json_on_one_line_carries_the_marker_as_a_member_in_key_position() {
        let compact = format!(
            "{{\"{MARKER}\": \"projection. Do not edit.\", \"count\": 3, \"items\": [\"a\"]}}\n"
        );
        assert!(carries_marker("out/compact.json", &compact));
        assert_eq!(
            kind_named("out/compact.json", &compact).as_deref(),
            Some("projection")
        );

        // After a `,`, as the second member.
        let second = format!("{{\"count\": 3, \"{MARKER}\": \"graph_export. \"}}\n");
        assert_eq!(
            kind_named("out/compact.json", &second).as_deref(),
            Some("graph_export")
        );
    }

    #[test]
    fn json_on_one_line_does_not_carry_the_marker_inside_a_string_value() {
        // The quoted word is inside a string, so its quotes are escaped and it
        // is not in key position, even with a `:` after it.
        let mentions = format!("{{\"note\": \"\\\"{MARKER}\\\": x\"}}\n");
        assert!(!carries_marker("out/compact.json", &mentions));

        // After a `,` with no `:` after it, the quoted word is not a key.
        let value = format!("{{\"a\": 1, \"{MARKER}\"}}\n");
        assert!(!carries_marker("out/compact.json", &value));
    }

    #[test]
    fn a_json_path_carries_only_a_json_member_and_not_a_front_matter_one() {
        // A probe result's bytes: a Markdown document whose front matter holds
        // the member. At a `.md` path that is the marker (#1466, #1513).
        let front = format!(
            "---\nid: HW-RESULT-x\n{}\n---\n\n# A result\n",
            marker_member("probe_result")
        );
        assert!(carries_marker("docs/x.md", &front));

        // At a `.json` path the text is not a JSON object, so its member is not
        // a JSON marker, and the generator reports the output as unread.
        let json = "runs/probe-results/first-regression.json";
        assert!(!carries_marker(json, &front));
        assert_eq!(kind_named(json, &front), None);
        assert!(!built_at_publish(json, &front));

        // Any text before the object is not an object either, wherever the
        // member sits after it.
        let preamble = format!("# note\n{{\n  \"{MARKER}\": \"graph_export. \"\n}}\n");
        assert!(!carries_marker(json, &preamble));
        // A brace later on the first line does not open an object either.
        let later_brace = format!("note: {{\n\"{MARKER}\": \"graph_export. \"\n");
        assert!(!carries_marker(json, &later_brace));

        // The control: the object form still carries at the same path, with
        // blank lines before the brace.
        let object = format!(
            "\n\n{{\n  \"{MARKER}\": \"{}\"\n}}\n",
            marker_text("probe_result")
        );
        assert!(carries_marker(json, &object));
        assert_eq!(kind_named(json, &object).as_deref(), Some("probe_result"));
    }

    #[test]
    fn a_commented_format_carries_only_its_own_comment_on_the_first_line() {
        // A compact JSON object is not a comment, at a Markdown path or a YAML
        // or TOML one, even when the member opens it.
        let compact = format!("{{\"{MARKER}\": \"graph_export. \"}}\n");
        for path in ["docs/x.md", "out/x.yml", "out/x.toml"] {
            assert!(!carries_marker(path, &compact), "{path}");
            assert_eq!(kind_named(path, &compact), None, "{path}");
        }

        // An HTML comment is Markdown's syntax and not YAML's, and a hash
        // comment is YAML's and not Markdown's.
        let html = format!("<!-- {MARKER} shelf_index. -->\n");
        assert!(carries_marker("docs/x.md", &html));
        assert!(!carries_marker("out/x.yml", &html));
        let hash = format!("# {MARKER} agent_rules. \n");
        assert!(carries_marker("out/x.yml", &hash));
        assert!(!carries_marker("docs/x.md", &hash));

        // The comment has to hold the word: a first line that is an authored
        // comment is not a marker, and most YAML and many Markdown files open
        // with one.
        assert!(!carries_marker(
            "out/x.yml",
            "# an authored comment\na: 1\n"
        ));
        assert!(!carries_marker("docs/x.md", "<!-- a note -->\n# x\n"));

        // `<!--` opens the comment, and any other tag does not.
        assert!(!carries_marker(
            "docs/x.md",
            &format!("<p>{MARKER} shelf_index.</p>\n")
        ));

        // Indentation before the comment does not change its syntax.
        assert!(carries_marker("docs/x.md", &format!("  {html}")));
        assert!(carries_marker("out/x.yml", &format!("  {hash}")));

        // The census asks about a first line alone, at a `.md` path: the
        // comment carries, and the opening fence of a block does not.
        assert!(carries_marker("a.md", html.trim_end()));
        assert!(!carries_marker("a.md", "---"));
    }

    #[test]
    fn a_format_the_emitters_write_is_one_to_open_and_nothing_else_is() {
        for path in [
            "docs/spec/README.md",
            "docs/notes.markdown",
            "docs/exports/site.json",
            "docs/rules.yml",
            "docs/rules.yaml",
            "docs/nav.toml",
            "docs/requirements/traceability.csv",
        ] {
            assert!(marks_format(path), "{path} is a format a projection writes");
        }
        for path in [
            "docs/diagram.png",
            "docs/bundle.tar.gz",
            "docs/LICENSE",
            "docs/README.MD",
            "docs/site.JSON",
            "docs/json",
            "docs.json/LICENSE",
            "docs/.htaccess",
        ] {
            assert!(
                !marks_format(path),
                "{path} is not a format a projection writes"
            );
        }
    }

    #[test]
    fn the_kind_reads_back_out_of_the_line_the_writer_wrote() {
        // The property that matters: what `marker` writes, `kind_named` reads,
        // for every format. A writer and a reader that agree by construction
        // are the whole reason this crate exists.
        for (kind, path) in [
            ("shelf_index", "docs/spec/README.md"),
            ("agent_rules", "docs/rules.yml"),
            ("site_nav", "docs/nav.toml"),
        ] {
            let line = marker(kind, path).expect("a commented format");
            assert_eq!(kind_named(path, &line).as_deref(), Some(kind));
        }
        let json = format!(
            "{{\n  \"{MARKER}\": \"{}\"\n}}\n",
            marker_text("graph_export")
        );
        assert_eq!(
            kind_named("docs/graph.json", &json).as_deref(),
            Some("graph_export")
        );
        let published = format!(
            "{{\n  \"{MARKER}\": \"{}\"\n}}\n",
            published_marker_text("graph_export")
        );
        assert_eq!(
            kind_named("exports/graph.json", &published).as_deref(),
            Some("graph_export")
        );
    }

    #[test]
    fn the_published_clause_reads_back_out_of_the_marker_and_nowhere_else() {
        // What `published_marker_text` writes, `built_at_publish` reads, in the
        // pretty and the compact shape a JSON writer prints (#1415).
        let published = published_marker_text("graph_export");
        let pretty = format!("{{\n  \"{MARKER}\": \"{published}\"\n}}\n");
        assert!(built_at_publish("exports/graph.json", &pretty));
        let compact = format!("{{\"{MARKER}\":\"{published}\",\"nodes\":[]}}\n");
        assert!(built_at_publish("exports/graph.json", &compact));

        // The marker `headwater generate` writes is not a publish-time one.
        let generated = format!(
            "{{\n  \"{MARKER}\": \"{}\"\n}}\n",
            marker_text("graph_export")
        );
        assert!(carries_marker("docs/graph.json", &generated));
        assert!(!built_at_publish("docs/graph.json", &generated));

        // A bare marker names no kind and states no clause.
        for bare in [
            format!("<!-- {MARKER} -->\n"),
            format!("{{\n  \"{MARKER}\": \"\"\n}}\n"),
        ] {
            assert!(!built_at_publish("docs/x.md", &bare), "{bare}");
            assert!(!built_at_publish("out/x.json", &bare), "{bare}");
        }

        // The clause quoted in a value of a file whose marker is generate's is
        // not a claim, and neither is the clause in a file with no marker.
        let quoting = format!(
            "{{\n  \"{MARKER}\": \"{}\",\n  \"note\": \"{published}\"\n}}\n",
            marker_text("graph_export")
        );
        assert!(!built_at_publish("docs/graph.json", &quoting));
        let unmarked = format!("{{\n  \"note\": \"{published}\"\n}}\n");
        assert!(!built_at_publish("docs/graph.json", &unmarked));

        // On one compact line the marker's value ends at its closing quote, so
        // a later member that quotes a whole published marker is not read.
        let compact_quoting =
            format!("{{\"{MARKER}\":\"\",\"note\":\"{published}\",\"nodes\":[]}}\n");
        assert!(carries_marker("out/compact.json", &compact_quoting));
        assert!(!built_at_publish("out/compact.json", &compact_quoting));

        // The clause opens the text after the kind, and anywhere later in the
        // marker it is not the claim the writer makes.
        let later = format!(
            "{{\n  \"{MARKER}\": \"graph_export. Edit the corpus. {BUILT_AT_PUBLISH}.\"\n}}\n"
        );
        assert!(!built_at_publish("docs/graph.json", &later));

        // The clause before the kind's period is not the clause after it.
        let misplaced = format!("{{\n  \"{MARKER}\": \"{BUILT_AT_PUBLISH}.\"\n}}\n");
        assert!(!built_at_publish("docs/graph.json", &misplaced));
    }

    #[test]
    fn a_marker_that_names_nothing_reads_back_as_nothing() {
        // A hand-written marker is usually the bare word. It still marks the
        // file, and it names no kind, and those are two different answers.
        let bare = format!("<!-- {MARKER} -->\n");
        assert!(carries_marker("docs/spec/open-obligations.md", &bare));
        assert_eq!(kind_named("docs/spec/open-obligations.md", &bare), None);
    }

    #[test]
    fn a_markdown_document_carries_the_marker_inside_its_front_matter_block() {
        let generated = format!(
            "---\nid: HW-REG-open-questions\n{}\n---\n\n## Q1\n",
            marker_member("shelf_sections")
        );
        assert!(carries_marker("docs/spec/open-questions.md", &generated));
        assert_eq!(
            kind_named("docs/spec/open-questions.md", &generated).as_deref(),
            Some("shelf_sections")
        );

        // The guard the block rule has to keep: a member is a member of the
        // block, and a body that quotes one is prose. This repository's own
        // specification is a document that does exactly that.
        let quoting = format!(
            "---\nid: HW-SPEC-engine\n---\n\nA projection writes {}.\n",
            marker_member("shelf_sections")
        );
        assert!(!carries_marker(
            "docs/spec/engine-architecture.md",
            &quoting
        ));

        // And a file whose body opens a second `---` block does not reach the
        // rule either, because the block ends at the first fence after the
        // first line.
        let fenced = format!(
            "---\nid: HW-SPEC-engine\n---\n\n---\n{}\n---\n",
            marker_member("shelf_sections")
        );
        assert!(!carries_marker("docs/spec/engine-architecture.md", &fenced));
    }

    #[test]
    fn a_file_with_no_marker_names_no_kind() {
        assert!(!carries_marker("docs/spec/01-concepts.md", "# A title\n"));
        assert_eq!(kind_named("docs/spec/01-concepts.md", "# A title\n"), None);
    }
}
