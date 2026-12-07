// SPDX-License-Identifier: Apache-2.0
//! Front matter in a comment header, for a file that is not Markdown.
//!
//! A shelf may declare a comment form, and a file on that shelf that is not
//! Markdown carries its facets in a block of comment lines at the top
//! ([HW-DR-0149](../../../../docs/decisions/0149-a-shelf-may-declare-a-comment-form-and-a-file-on-it-that-is-not-markdown-carries-its-front-matter-in-a-comment-header.md)):
//!
//! ```text
//! # ---
//! # id: ACME-SC-0001
//! # status: draft
//! # ---
//! Feature: login
//! ```
//!
//! The fences are [`crate::split`]'s with the prefix and one space in front,
//! and the closing fence is decided by [`crate::split::closes_block`] on the
//! rest of the line, so the rule has one statement. Each line between the
//! fences is the prefix alone, or the prefix, one space and YAML. Any other
//! line is a broken header, and the file is unreadable rather than untyped.
//!
//! The prefix and its space are replaced by the same number of spaces before
//! the YAML loads, so the loader reads a root mapping indented by two or three
//! columns. Every byte offset and every column it reports is then already a
//! file coordinate, and [`headwater_yaml::Origin`] needs no column correction.
//!
//! The body is empty. What follows the header is code, and a Markdown scan of
//! it would read each `#` comment line as a heading. The body digest is still
//! taken over the bytes after the header, so a digest that tracks the document
//! tracks the code.

use crate::error::{ParseError, Reason};
use crate::lines::Lines;
use crate::{text_of, Body, Document, Shared};
use headwater_yaml::{Origin, Span, Value};
use std::sync::Arc;

const BOM: &str = "\u{feff}";

/// The comment form a shelf declares for the files on it that are not
/// Markdown. The names are the declaration's values: `hash` and
/// `double_dash`. A literal `#` would be a YAML comment, so `comment: #`
/// would load as no value at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CommentStyle {
    /// `#`: shell, YAML, TOML, Gherkin and most scripting languages.
    Hash,
    /// `--`: SQL and Lua.
    DoubleDash,
}

impl CommentStyle {
    /// Every form, in the order the declaration lists them.
    pub const ALL: [CommentStyle; 2] = [CommentStyle::Hash, CommentStyle::DoubleDash];

    /// The value a shelf writes for this form.
    pub fn name(self) -> &'static str {
        match self {
            CommentStyle::Hash => "hash",
            CommentStyle::DoubleDash => "double_dash",
        }
    }

    /// The form a shelf names, or `None` for a value outside the set.
    pub fn named(name: &str) -> Option<CommentStyle> {
        CommentStyle::ALL
            .into_iter()
            .find(|style| style.name() == name)
    }

    /// The characters that open a comment line in this form.
    pub fn prefix(self) -> &'static str {
        match self {
            CommentStyle::Hash => "#",
            CommentStyle::DoubleDash => "--",
        }
    }

    /// Whether one interpreter line may come before the opening fence. A
    /// shell script cannot move its `#!` line, and only the hash form has one.
    fn allows_shebang(self) -> bool {
        self == CommentStyle::Hash
    }
}

/// Parse a file whose front matter is a comment header in `style`.
///
/// A file whose first line, after a BOM and an allowed `#!` line, is not an
/// opening fence reports [`Reason::NoFrontMatter`], as [`crate::parse`] does
/// for a Markdown file, so the census reads it as untyped.
pub fn parse_commented(source: &str, style: CommentStyle) -> Result<Document, Vec<ParseError>> {
    parse_commented_with(source, style, None)
}

/// [`parse_commented`] over a shared source, for the reason
/// [`crate::parse_shared`] has.
pub fn parse_commented_shared(
    source: &Arc<String>,
    style: CommentStyle,
) -> Result<Document, Vec<ParseError>> {
    parse_commented_with(source, style, Some(source))
}

/// One line of the source: where it starts, and its text with the line end
/// kept.
fn lines_of(source: &str, from: usize) -> impl Iterator<Item = (usize, &str)> {
    let mut at = from;
    std::iter::from_fn(move || {
        if at >= source.len() {
            return None;
        }
        let end = source[at..].find('\n').map_or(source.len(), |i| at + i + 1);
        let line = (at, &source[at..end]);
        at = end;
        Some(line)
    })
}

/// The rest of `line` after `prefix` and one space, or `None` when the line
/// does not open that way.
fn after_prefix<'a>(line: &'a str, prefix: &str) -> Option<&'a str> {
    line.strip_prefix(prefix)?.strip_prefix(' ')
}

/// Whether `line` is the prefix alone, with nothing after it but a line end.
fn bare_prefix(line: &str, prefix: &str) -> bool {
    line.strip_prefix(prefix)
        .is_some_and(|rest| matches!(rest, "" | "\n" | "\r\n"))
}

/// Whether `line` is a fence in this form: the prefix, one space and a `---`
/// that [`crate::split::closes_block`] accepts.
fn is_fence(line: &str, prefix: &str) -> bool {
    after_prefix(line, prefix).is_some_and(|rest| crate::split::closes_block(rest.as_bytes()))
}

fn parse_commented_with(
    source: &str,
    style: CommentStyle,
    shared: Option<&Shared>,
) -> Result<Document, Vec<ParseError>> {
    let prefix = style.prefix();
    let bom = if source.starts_with(BOM) {
        BOM.len()
    } else {
        0
    };
    let mut lines = lines_of(source, bom).peekable();
    if style.allows_shebang() && lines.peek().is_some_and(|(_, line)| line.starts_with("#!")) {
        lines.next();
    }
    let Some((open_at, open)) = lines.next() else {
        return Err(vec![ParseError::at_start(Reason::NoFrontMatter)]);
    };
    // The opening fence needs a line after it, as `split` requires a newline
    // after `---`.
    if !is_fence(open, prefix) || !open.ends_with('\n') {
        return Err(vec![ParseError::at_start(Reason::NoFrontMatter)]);
    }
    let yaml_start = open_at + open.len();

    let index = Lines::new(source);
    let mut padded = String::new();
    let mut close = None;
    for (at, line) in lines {
        if is_fence(line, prefix) {
            close = Some((at, line));
            break;
        }
        // The prefix and the space after it become spaces of the same width,
        // so every column the loader reports is a file column.
        let width = match after_prefix(line, prefix) {
            Some(_) => prefix.len() + 1,
            None if bare_prefix(line, prefix) => prefix.len(),
            None => {
                let end = at + line.trim_end_matches(['\n', '\r']).len();
                return Err(vec![ParseError::new(
                    Reason::UncommentedHeaderLine(prefix),
                    Span::new(index.position(source, at), index.position(source, end)),
                )]);
            }
        };
        padded.extend(std::iter::repeat_n(' ', width));
        padded.push_str(&line[width..]);
    }
    let Some((close_at, close_line)) = close else {
        return Err(vec![ParseError::at_start(Reason::UnterminatedFrontMatter)]);
    };

    let open_position = index.position(source, open_at);
    let fence_end = close_at + close_line.trim_end_matches(['\n', '\r']).len();
    let block = Span::new(open_position, index.position(source, fence_end));
    let body_offset = close_at + close_line.len();

    let loaded = headwater_yaml::load_with(
        &padded,
        headwater_yaml::Options::front_matter(Origin::new(open_position.line + 1, yaml_start)),
    );
    let root = match loaded {
        Ok(root) => root,
        Err(errors) => return Err(errors.into_iter().map(ParseError::from).collect()),
    };
    let facets = match root.value {
        Value::Map(map) => map,
        other => {
            return Err(vec![ParseError::new(
                Reason::NotAMapping(other.kind_name()),
                root.span,
            )])
        }
    };

    Ok(Document {
        facets,
        block,
        body: Body::default(),
        body_digest: text_of(source, shared, body_offset),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(document: &Document, key: &str) -> String {
        document
            .facets
            .get(key)
            .and_then(|value| value.as_scalar())
            .map(|scalar| scalar.text.clone())
            .unwrap_or_default()
    }

    fn reasons(result: Result<Document, Vec<ParseError>>) -> Vec<Reason> {
        result
            .expect_err("the header is refused")
            .into_iter()
            .map(|error| error.reason)
            .collect()
    }

    #[test]
    fn a_hash_header_parses_and_the_body_is_empty() {
        let source = "# ---\n# id: SC-1\n# status: draft\n#\n# relations:\n#   traces_to: [docs/a.md]\n# ---\nFeature: login\n  # a comment\n  Scenario: [a link](b.md)\n";
        let document = parse_commented(source, CommentStyle::Hash).expect("parses");
        assert_eq!(text(&document, "id"), "SC-1");
        assert_eq!(text(&document, "status"), "draft");
        let relations = document.facets.get("relations").and_then(|v| v.as_map());
        assert!(relations.is_some_and(|map| map.get("traces_to").is_some()));
        assert_eq!(document.body, Body::default());
        assert_eq!(document.block.start.line, 1);
        assert_eq!(document.block.end.line, 7);
        // The digest is over the code after the header, not over nothing.
        assert_eq!(
            document.body_digest(),
            body_digest("Feature: login\n  # a comment\n  Scenario: [a link](b.md)\n")
        );
    }

    #[test]
    fn a_double_dash_header_parses() {
        let source = "-- ---\n-- id: DR-1\n-- status: current\n-- ---\nSELECT 1;\n";
        let document = parse_commented(source, CommentStyle::DoubleDash).expect("parses");
        assert_eq!(text(&document, "id"), "DR-1");
        assert_eq!(text(&document, "status"), "current");
    }

    #[test]
    fn a_header_in_the_other_form_is_no_front_matter() {
        let source = "-- ---\n-- id: DR-1\n-- ---\n";
        assert_eq!(
            reasons(parse_commented(source, CommentStyle::Hash)),
            vec![Reason::NoFrontMatter]
        );
    }

    #[test]
    fn a_shebang_line_may_precede_a_hash_header_and_not_a_double_dash_one() {
        let source = "#!/bin/sh\n# ---\n# id: RUN-1\n# ---\necho hi\n";
        let document = parse_commented(source, CommentStyle::Hash).expect("parses");
        assert_eq!(text(&document, "id"), "RUN-1");
        assert_eq!(document.block.start.line, 2);
        let dashed = "#!/bin/sh\n-- ---\n-- id: RUN-1\n-- ---\n";
        assert_eq!(
            reasons(parse_commented(dashed, CommentStyle::DoubleDash)),
            vec![Reason::NoFrontMatter]
        );
        // Only one such line: a second one is not a header on line one.
        let two = "#!/bin/sh\n#!again\n# ---\n# id: RUN-1\n# ---\n";
        assert_eq!(
            reasons(parse_commented(two, CommentStyle::Hash)),
            vec![Reason::NoFrontMatter]
        );
    }

    #[test]
    fn a_header_that_is_not_on_the_first_line_is_no_front_matter() {
        let source = "\n# ---\n# id: SC-1\n# ---\n";
        assert_eq!(
            reasons(parse_commented(source, CommentStyle::Hash)),
            vec![Reason::NoFrontMatter]
        );
        assert_eq!(
            reasons(parse_commented("Feature: x\n", CommentStyle::Hash)),
            vec![Reason::NoFrontMatter]
        );
    }

    #[test]
    fn a_line_without_the_prefix_inside_the_header_is_refused_at_that_line() {
        let source = "# ---\n# id: SC-1\nstatus: draft\n# ---\n";
        let errors = parse_commented(source, CommentStyle::Hash).expect_err("refused");
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].reason, Reason::UncommentedHeaderLine("#"));
        assert_eq!(errors[0].span.start.line, 3);
        assert_eq!(errors[0].span.start.col, 1);
        // The prefix with no space after it is not a header line either.
        let tight = "# ---\n#id: SC-1\n# ---\n";
        assert_eq!(
            reasons(parse_commented(tight, CommentStyle::Hash)),
            vec![Reason::UncommentedHeaderLine("#")]
        );
    }

    /// A fence is the prefix, one space and `---`, as a header line is the
    /// prefix and one space. `#---` closes nothing, and it is a broken line.
    #[test]
    fn a_fence_without_the_space_is_not_a_fence() {
        assert_eq!(
            reasons(parse_commented(
                "#---\n# id: SC-1\n#---\n",
                CommentStyle::Hash
            )),
            vec![Reason::NoFrontMatter]
        );
        assert_eq!(
            reasons(parse_commented(
                "# ---\n# id: SC-1\n#---\n",
                CommentStyle::Hash
            )),
            vec![Reason::UncommentedHeaderLine("#")]
        );
    }

    #[test]
    fn an_unterminated_header_is_refused() {
        let source = "# ---\n# id: SC-1\n";
        assert_eq!(
            reasons(parse_commented(source, CommentStyle::Hash)),
            vec![Reason::UnterminatedFrontMatter]
        );
    }

    #[test]
    fn the_empty_header_parses_to_no_facets() {
        let document = parse_commented("# ---\n# ---\ncode\n", CommentStyle::Hash).expect("parses");
        assert!(document.facets.is_empty());
        assert_eq!(document.body_digest(), body_digest("code\n"));
    }

    #[test]
    fn a_closing_fence_with_text_after_it_does_not_close_the_header() {
        let source = "# ---\n# id: SC-1\n# ----\n# ---\n";
        // `# ----` is a YAML line, not a fence, and the loader reads it.
        let result = parse_commented(source, CommentStyle::Hash);
        assert!(!reasons(result).contains(&Reason::UnterminatedFrontMatter));
    }

    #[test]
    fn a_facet_span_is_a_file_line_and_column() {
        let source = "#!/bin/sh\n# ---\n# id: SC-1\n#\n# status: draft\n# ---\n";
        let document = parse_commented(source, CommentStyle::Hash).expect("parses");
        let status = document.facets.get("status").expect("status");
        assert_eq!(status.span.start.line, 5);
        // `# status: draft`: the value starts at column 11.
        assert_eq!(status.span.start.col, 11);
        assert_eq!(
            &source[status.span.start.offset..status.span.end.offset],
            "draft"
        );

        let dashed = "-- ---\r\n-- id: DR-1\r\n-- ---\r\n";
        let document = parse_commented(dashed, CommentStyle::DoubleDash).expect("parses");
        let id = document.facets.get("id").expect("id");
        assert_eq!((id.span.start.line, id.span.start.col), (2, 8));
        assert_eq!(&dashed[id.span.start.offset..id.span.end.offset], "DR-1");
    }

    #[test]
    fn a_bom_before_the_header_is_skipped() {
        let source = "\u{feff}-- ---\n-- id: DR-1\n-- ---\n";
        let document = parse_commented(source, CommentStyle::DoubleDash).expect("parses");
        assert_eq!(text(&document, "id"), "DR-1");
    }

    #[test]
    fn a_style_is_named_by_its_declared_value() {
        assert_eq!(CommentStyle::named("hash"), Some(CommentStyle::Hash));
        assert_eq!(
            CommentStyle::named("double_dash"),
            Some(CommentStyle::DoubleDash)
        );
        assert_eq!(CommentStyle::named("#"), None);
    }

    fn body_digest(text: &str) -> String {
        headwater_hash::digest(&headwater_hash::normalized(text.as_bytes()))
    }
}
