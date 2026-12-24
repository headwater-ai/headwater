// SPDX-License-Identifier: Apache-2.0
//! The copy of a source document's text into a generated file, with each
//! relative link rewritten so that it resolves from where the copy lands.
//!
//! Two projections copy text: an `agent_rules` file copies one section of the
//! document that governs it (HW-DR-0174), and a `shelf_sections` region copies
//! the whole body of each document on its shelf (HW-DR-0181). Both read the
//! source's own bytes and both rewrite links the same way, so the code is here
//! once and each caller says only which part it copies and where the copy lands.
//! The rewrite itself is [`headwater_doc::relink`], which `headwater split`
//! uses too (#2351).

use crate::shelf_index;
use headwater_doc::relink::{self, Links, Reach};

/// The section of `document` headed `name`, as the source's own bytes: from
/// the first heading outside a block quote whose text is `name`, to the next
/// heading outside a block quote at the same level or above, or to the end of
/// the body, with the white space at its end removed (HW-DR-0174). The text
/// of a heading is what a reader sees, without an explicit `{#id}`. The
/// parse finds a heading, so a `#` line inside a fence is none.
///
/// `None` where no heading has that text.
pub(crate) fn section(document: &headwater_doc::Document, name: &str) -> Option<Section> {
    let (body, opens) = document.body_source()?;
    let headings: Vec<_> = document
        .body
        .headings()
        .filter(|heading| heading.quote_depth == 0)
        .collect();
    let at = headings.iter().position(|heading| {
        let text = match heading.explicit_id() {
            Some(explicit) => explicit.text,
            None => heading.text(),
        };
        text.trim() == name
    })?;
    let level = headings[at].level()?;
    let start = headings[at].span.start.offset.checked_sub(opens)?;
    let end = headings[at + 1..]
        .iter()
        .find(|heading| heading.level().is_some_and(|next| next <= level))
        .map_or(Some(body.len()), |next| {
            next.span.start.offset.checked_sub(opens)
        })?;
    piece(document, start, end)
}

/// The whole body of `document`, from its first line that holds anything to
/// its end, with the white space at its end removed (HW-DR-0181). The front
/// matter is not part of it. `None` where the census kept no body text.
pub(crate) fn body(document: &headwater_doc::Document) -> Option<Section> {
    let (body, _) = document.body_source()?;
    let mut start = 0;
    for line in body.split_inclusive('\n') {
        if !line.trim().is_empty() {
            break;
        }
        start += line.len();
    }
    piece(document, start, body.len())
}

/// The bytes `start..end` of the body of `document`, both counted from the
/// start of the body, with the links, the `href` values and the headings
/// that stand inside them.
fn piece(document: &headwater_doc::Document, start: usize, end: usize) -> Option<Section> {
    let (body, opens) = document.body_source()?;
    let text = body.get(start..end)?.trim_end();
    // Each heading outside a block quote, by the start of its line and its
    // level, for a caller that moves the headings of the copy.
    let headings = document
        .body
        .headings()
        .filter(|heading| heading.quote_depth == 0)
        .filter_map(|heading| {
            let at = heading.span.start.offset.checked_sub(opens)?;
            let level = heading.level()?;
            (at >= start && at < start + text.len()).then(|| {
                let line = text[..at - start].rfind('\n').map_or(0, |found| found + 1);
                SectionHeading { line, level }
            })
        })
        .collect();
    // No link of a copy reads a definition, and each definition stays where
    // it stands with its destination rewritten (#2552).
    let links = Links::copied(&document.body, body, opens, start..start + text.len())?;
    Some(Section {
        text: text.to_string(),
        links,
        headings,
    })
}

/// A section [`section`] found: its bytes, and each link inside it with its
/// range in those bytes.
pub(crate) struct Section {
    text: String,
    links: Links,
    headings: Vec<SectionHeading>,
}

/// One heading of a [`Section`], outside a block quote: where its line starts
/// in the section's bytes, and its level.
struct SectionHeading {
    line: usize,
    level: u8,
}

impl Section {
    /// Whether the section's bytes hold `needle`.
    pub(crate) fn holds(&self, needle: &str) -> bool {
        self.text.contains(needle)
    }

    /// The level of the highest heading of the section, or `None` where it
    /// holds no heading outside a block quote.
    pub(crate) fn highest(&self) -> Option<u8> {
        self.headings.iter().map(|heading| heading.level).min()
    }

    /// The section with every heading outside a block quote moved by `shift`
    /// levels, down where it is positive (HW-DR-0181). An ATX heading gains or
    /// loses `#` marks. A setext heading, whose underline can say level 1 or 2
    /// alone, becomes an ATX heading on its one line of text. Every link and
    /// `href` keeps its place in the moved bytes.
    ///
    /// `Err` names a setext heading whose text runs over more than one line,
    /// which an ATX heading cannot hold, and a level the shift would put
    /// outside 1 to 6. The caller declines the whole copy on either.
    pub(crate) fn shifted(self, shift: i16) -> Result<Section, String> {
        if shift == 0 {
            return Ok(self);
        }
        // Each edit: the range of the section's bytes it replaces, and what it
        // writes there. None of them meets a link, because each is the start
        // of a heading line or a whole underline line.
        let mut edits: Vec<(std::ops::Range<usize>, String)> = Vec::new();
        for heading in &self.headings {
            let level = i16::from(heading.level) + shift;
            if !(1..=6).contains(&level) {
                let bound = match level > 6 {
                    true => "past level 6",
                    false => "above level 1",
                };
                return Err(format!(
                    "a heading at level {} would move to level {level}, {bound}, and a Markdown \
                     heading stands at level 1 to 6",
                    heading.level
                ));
            }
            let marks = "#".repeat(usize::try_from(level).unwrap_or(0));
            let rest = &self.text[heading.line..];
            let line_end = rest
                .find('\n')
                .map_or(self.text.len(), |found| heading.line + found);
            let line = &self.text[heading.line..line_end];
            let indent = line.len() - line.trim_start().len();
            let content = &line[indent..];
            if content.starts_with('#') {
                let hashes = content.bytes().take_while(|byte| *byte == b'#').count();
                let at = heading.line + indent;
                edits.push((at..at + hashes, marks));
                continue;
            }
            // A setext heading: the line after its text is the underline.
            let next = (line_end + 1).min(self.text.len());
            let underline_end = self.text[next..]
                .find('\n')
                .map_or(self.text.len(), |found| next + found);
            let underline = self.text[next..underline_end].trim();
            let ruled = !underline.is_empty()
                && (underline.bytes().all(|byte| byte == b'=')
                    || underline.bytes().all(|byte| byte == b'-'));
            if !ruled {
                return Err(
                    "a setext heading runs over more than one line, and the copy can move a \
                     heading only where its text is one line"
                        .to_string(),
                );
            }
            edits.push((heading.line..heading.line + indent, format!("{marks} ")));
            // The line end after the text and the underline go, so the
            // heading is one line, ended by the underline's own line end.
            edits.push((line_end..underline_end, String::new()));
        }
        edits.sort_by_key(|(range, _)| range.start);
        let moved = |at: usize| -> usize {
            let mut to = at as isize;
            for (range, replacement) in &edits {
                if range.end <= at {
                    to += replacement.len() as isize - range.len() as isize;
                }
            }
            to as usize
        };
        let mut text = String::new();
        let mut from = 0;
        for (range, replacement) in &edits {
            text.push_str(&self.text[from..range.start]);
            text.push_str(replacement);
            from = range.end;
        }
        text.push_str(&self.text[from..]);
        Ok(Section {
            text,
            links: self.links.moved(moved),
            headings: Vec::new(),
        })
    }
}

/// The text of `section` with each relative link rewritten so it resolves
/// from the directory `from` of the file it is copied into, for a source at
/// `source` (HW-DR-0174). [`resolved`] states each new destination, and
/// [`Links::rewritten`] states what becomes of each link form. A reference link
/// becomes an inline one, and each reference definition stays where the source
/// wrote it with its destination rewritten (#2552), because [`piece`] read the
/// links with [`Links::copied`]. The copy removes no definition and gains no line of the engine's own. Line ends
/// are written as LF, the line end of the rest of a generated file. A region
/// of an authored file takes its line end later, where the run reads that file
/// ([`crate::Region::in_line_end_of`]).
///
/// Also returns each relative link, and each reference definition with a
/// relative destination, that the copy leaves as written, as the source
/// writes it, for the run to name.
pub(crate) fn relinked(section: &Section, source: &str, from: &str) -> (String, Vec<String>) {
    let (text, left) = section.links.rewritten(&section.text, false, |written| {
        match resolved(written, source, from) {
            Some(destination) => Reach::At(destination),
            None => Reach::Kept,
        }
    });
    let left = left.into_iter().map(|left| left.shown).collect();
    (text.replace("\r\n", "\n"), left)
}

/// The destination `written` in the source at `source`, written relative to
/// the directory `from`. A path is counted from the source's directory, and a
/// fragment alone names a heading of the source, so it becomes the source plus
/// the fragment. `None` where it is to be left as written: an external
/// destination, an absolute path, and a path that climbs above the top level.
pub(crate) fn resolved(written: &str, source: &str, from: &str) -> Option<String> {
    if written.is_empty()
        || written.starts_with('/')
        || headwater_doc::address::is_external(written)
    {
        return None;
    }
    let split = written.find(['#', '?']).unwrap_or(written.len());
    let (path, rest) = written.split_at(split);
    let target = match path.is_empty() {
        true => source.to_string(),
        false => relink::reached(&shelf_index::parent_of(source), path)?,
    };
    if target.is_empty() {
        return None;
    }
    Some(format!("{}{rest}", relink::relative(from, &target)))
}

#[cfg(test)]
mod tests {
    use super::{body, relinked};

    /// The whole body of `source`, its headings moved by `shift`, its links
    /// rewritten for a file at `docs/spec/x.md` over a source at
    /// `docs/a/b.md`.
    fn copied(source: &str, shift: i16) -> Result<String, String> {
        let document = headwater_doc::parse(source).expect("it parses");
        let found = body(&document).expect("the body is read");
        let moved = found.shifted(shift)?;
        Ok(relinked(&moved, "docs/a/b.md", "docs/spec").0)
    }

    /// The body opens at its first line that holds anything, and leaves the
    /// front matter out (HW-DR-0181).
    #[test]
    fn a_body_is_every_byte_after_the_front_matter() {
        let source = "---\nid: X\n---\n\n\n# Title\n\nFirst.\n\n";
        assert_eq!(copied(source, 0).as_deref(), Ok("# Title\n\nFirst."));
    }

    /// An ATX heading gains a `#` for each level, a link inside it keeps its
    /// place and is rewritten, and a `#` line in a fence is code.
    #[test]
    fn an_atx_heading_moves_down_and_its_links_follow() {
        let source = "---\nid: X\n---\n\n# Title [c](c.md)\n\n```\n# not a heading\n```\n\n## Part\n\n[self](#part)\n";
        assert_eq!(
            copied(source, 2).as_deref(),
            Ok("### Title [c](../a/c.md)\n\n```\n# not a heading\n```\n\n#### Part\n\n[self](../a/b.md#part)")
        );
    }

    /// A setext heading becomes an ATX heading on its one line, and the links
    /// after it keep their place.
    #[test]
    fn a_setext_heading_becomes_an_atx_heading() {
        let source = "---\nid: X\n---\n\nTitle\n=====\n\nSub\n---\n\n[c](c.md)\n";
        assert_eq!(
            copied(source, 1).as_deref(),
            Ok("## Title\n\n### Sub\n\n[c](../a/c.md)")
        );
    }

    /// Each reference definition of the body stays in the copy with its
    /// destination rewritten (#2552). A heading that moves before a
    /// definition moves the definition with it, and the marks that a setext
    /// heading right under a definition gains are not read as part of it.
    /// Each reference link is inline.
    #[test]
    fn a_definition_is_rewritten_where_the_headings_above_it_moved() {
        let source = "---\nid: X\n---\n\n# Title\n\nSee [the note][n] and [n].\n\n[n]: c.md \"T\"\n[unused]: d.md\nSub\n---\n\nLast [x][web].\n\n[web]: https://x.example/a\n";
        let expected = "### Title\n\nSee [the note](../a/c.md \"T\") and [n](../a/c.md \"T\").\n\n[n]: ../a/c.md \"T\"\n[unused]: ../a/d.md\n#### Sub\n\nLast [x](https://x.example/a).\n\n[web]: https://x.example/a";
        assert_eq!(copied(source, 2).as_deref(), Ok(expected));
        // A CRLF body keeps the same lines, and the copy is LF.
        assert_eq!(
            copied(&source.replace('\n', "\r\n"), 2).as_deref(),
            Ok(expected)
        );
    }

    /// A shift past level 6 and a setext heading over two lines are refused,
    /// and the caller declines the whole copy.
    #[test]
    fn a_shift_that_cannot_hold_is_refused() {
        let deep = "---\nid: X\n---\n\n# Title\n\n###### Deep\n";
        let refused = copied(deep, 1).expect_err("level 7 is refused");
        assert!(refused.contains("past level 6"), "{refused}");
        let long = "---\nid: X\n---\n\nTwo\nlines\n=====\n";
        let refused = copied(long, 1).expect_err("two lines are refused");
        assert!(refused.contains("more than one line"), "{refused}");
    }
}
