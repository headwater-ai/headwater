// SPDX-License-Identifier: Apache-2.0
//! The copy of a source document's text into a generated file, with each
//! relative link rewritten so that it resolves from where the copy lands.
//!
//! Two projections copy text: an `agent_rules` file copies one section of the
//! document that governs it (HW-DR-0174), and a `shelf_sections` region copies
//! the whole body of each document on its shelf (HW-DR-0181). Both read the
//! source's own bytes and both rewrite links the same way, so the code is here
//! once and each caller says only which part it copies and where the copy lands.

use crate::shelf_index;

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
    let text = body.get(start..end)?.trim_end();
    let links = document
        .body
        .links
        .iter()
        .filter_map(|link| {
            let from = link.span.start.offset.checked_sub(opens)?;
            let to = link.span.end.offset.checked_sub(opens)?;
            (from >= start && to <= start + text.len()).then(|| SectionLink {
                range: from - start..to - start,
                destination: link.destination.clone(),
                form: link.form,
                image: link.image,
            })
        })
        .collect();
    // Raw HTML arrives as an HTML block, or as a run of code inside another
    // block that is as long as its span, which a code span is not. A run of
    // a fence is code too, and holds no HTML. Each piece is the source's own
    // bytes, and pieces that meet are one stretch, so that a tag that runs
    // over a line end of an HTML block is read whole.
    let mut pieces: Vec<std::ops::Range<usize>> = Vec::new();
    for block in &document.body.blocks {
        if block.kind == headwater_doc::body::BlockKind::Code {
            continue;
        }
        for run in &block.runs {
            let html = block.kind == headwater_doc::body::BlockKind::Html
                || (run.ownership == headwater_doc::body::Ownership::Code
                    && run.text.len() == run.span.end.offset - run.span.start.offset);
            let (Some(from), Some(to)) = (
                run.span.start.offset.checked_sub(opens),
                run.span.end.offset.checked_sub(opens),
            ) else {
                continue;
            };
            // An HTML block holds its line end, which the trimmed section
            // may not.
            if html && from >= start && from < start + text.len() {
                pieces.push(from - start..to.min(start + text.len()) - start);
            }
        }
    }
    pieces.sort_by_key(|piece| piece.start);
    let mut stretches: Vec<std::ops::Range<usize>> = Vec::new();
    for piece in pieces {
        match stretches.last_mut() {
            Some(last)
                if text[last.end.min(piece.start)..piece.start]
                    .trim()
                    .is_empty() =>
            {
                last.end = last.end.max(piece.end);
            }
            _ => stretches.push(piece),
        }
    }
    let hrefs = stretches
        .into_iter()
        .flat_map(|stretch| {
            anchors(&text[stretch.clone()])
                .into_iter()
                .map(move |found| match found {
                    Ok(href) => Ok(Href {
                        range: stretch.start + href.range.start..stretch.start + href.range.end,
                        quote: href.quote,
                    }),
                    Err(tag) => Err(stretch.start + tag.start..stretch.start + tag.end),
                })
        })
        .collect();
    Some(Section {
        text: text.to_string(),
        links,
        hrefs,
    })
}

/// The `href` value of an `<a>` tag in raw HTML: its range, without the quote
/// around it, and that quote.
struct Href {
    range: std::ops::Range<usize>,
    quote: Option<char>,
}

/// Each `href` of an `<a>` tag in `html`, or the range of a tag whose
/// attributes cannot be read, such as one whose quote is never closed. A
/// comment is skipped. Each range is in `html`.
fn anchors(html: &str) -> Vec<Result<Href, std::ops::Range<usize>>> {
    let bytes = html.as_bytes();
    let len = bytes.len();
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(open) = html[at..].find('<').map(|found| at + found) {
        if html[open..].starts_with("<!--") {
            at = html[open + 4..]
                .find("-->")
                .map_or(len, |found| open + 4 + found + 3);
            continue;
        }
        at = open + 1;
        let name_end = html[open + 1..]
            .find(|c: char| !c.is_ascii_alphanumeric())
            .map_or(len, |found| open + 1 + found);
        if !html[open + 1..name_end].eq_ignore_ascii_case("a") {
            continue;
        }
        let mut i = name_end;
        loop {
            while i < len && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            match bytes.get(i) {
                None => break,
                Some(b'>') => {
                    i += 1;
                    break;
                }
                Some(b'/') => {
                    i += 1;
                    continue;
                }
                Some(_) => {}
            }
            let name_start = i;
            while i < len
                && !bytes[i].is_ascii_whitespace()
                && !matches!(bytes[i], b'=' | b'>' | b'/')
            {
                i += 1;
            }
            let name = &html[name_start..i];
            let mut j = i;
            while j < len && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if bytes.get(j) != Some(&b'=') {
                continue;
            }
            j += 1;
            while j < len && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            let (range, quote) = match bytes.get(j) {
                Some(&quote @ (b'"' | b'\'')) => match html[j + 1..].find(char::from(quote)) {
                    Some(found) => (j + 1..j + 1 + found, Some(char::from(quote))),
                    None => {
                        out.push(Err(open..len));
                        i = len;
                        break;
                    }
                },
                _ => {
                    let from = j;
                    while j < len && !bytes[j].is_ascii_whitespace() && bytes[j] != b'>' {
                        j += 1;
                    }
                    (from..j, None)
                }
            };
            i = range.end + usize::from(quote.is_some());
            if name.eq_ignore_ascii_case("href") {
                out.push(Ok(Href { range, quote }));
            }
        }
        at = at.max(i);
    }
    out
}

/// A section [`section`] found: its bytes, each link inside it with its
/// range in those bytes, and each `href` of an `<a>` tag in its raw HTML, or
/// the range of a tag whose attributes cannot be read.
pub(crate) struct Section {
    text: String,
    links: Vec<SectionLink>,
    hrefs: Vec<Result<Href, std::ops::Range<usize>>>,
}

struct SectionLink {
    range: std::ops::Range<usize>,
    destination: String,
    form: headwater_doc::body::LinkForm,
    image: bool,
}

/// The text of `section` with each relative link rewritten so it resolves
/// from the directory `from` of the file it is copied into, for a source at
/// `source` (HW-DR-0174). A path is counted from the source's directory and
/// then written relative to `from`, with [`shelf_index::relative`] as the pointer
/// link is. A fragment alone names a heading of the source, so it becomes the
/// source plus the fragment. A reference link becomes an inline one, because
/// its definition may stand outside the section. A destination written with
/// an escape is rewritten from what the parse read, and the `href` of an
/// `<a>` tag is rewritten the way a destination is. An external destination,
/// an absolute path, an autolink, and a path that climbs above the top level
/// are left as written. Line ends are written as LF, the line end of the rest
/// of the generated file.
///
/// Also returns each relative link that would resolve from the copy but
/// that the copy leaves as written, as the source writes it, for the run to
/// name.
pub(crate) fn relinked(section: &Section, source: &str, from: &str) -> (String, Vec<String>) {
    let mut edits: Vec<(std::ops::Range<usize>, String, String)> = Vec::new();
    let mut left = Vec::new();
    for found in &section.hrefs {
        let href = match found {
            Ok(href) => href,
            Err(tag) => {
                left.push(
                    section.text[tag.clone()]
                        .lines()
                        .next()
                        .unwrap_or("")
                        .to_string(),
                );
                continue;
            }
        };
        let written = &section.text[href.range.clone()];
        let shown = match href.quote {
            Some(quote) => format!("href={quote}{written}{quote}"),
            None => format!("href={written}"),
        };
        let Some(destination) = resolved(written, source, from) else {
            continue;
        };
        // A character reference in an attribute is not read here, so a value
        // that holds one is named rather than guessed at. So is a value that
        // the source's own path would break out of its quotes, such as a
        // fragment alone under a path with a space.
        let breaks = match href.quote {
            Some(quote) => destination.contains([quote, '&']),
            None => {
                destination.contains(|c: char| c.is_ascii_whitespace() || "\"'=<>`&".contains(c))
            }
        };
        match breaks {
            true => left.push(shown),
            false => edits.push((href.range.clone(), destination, shown)),
        }
    }
    for link in &section.links {
        let Some(destination) = resolved(&link.destination, source, from) else {
            continue;
        };
        // The parse ends a collapsed link before its `[]`.
        let mut range = link.range.clone();
        if link.form == headwater_doc::body::LinkForm::Collapsed
            && section.text[range.end..].starts_with("[]")
        {
            range.end += 2;
        }
        let raw = &section.text[range.clone()];
        match rewrite(raw, link, &destination) {
            Some((within, replacement)) => edits.push((
                range.start + within.start..range.start + within.end,
                replacement,
                raw.to_string(),
            )),
            None => left.push(raw.to_string()),
        }
    }
    // An inline link changes its destination alone, so an image inside a link
    // and the link around it are two edits that do not meet. A reference link
    // is written whole, and an edit inside it is left as written and named.
    edits.sort_by_key(|(range, _, _)| (range.start, std::cmp::Reverse(range.end)));
    let mut out = String::new();
    let mut at = 0;
    for (range, replacement, shown) in edits {
        if range.start < at {
            left.push(shown);
            continue;
        }
        out.push_str(&section.text[at..range.start]);
        out.push_str(&replacement);
        at = range.end;
    }
    out.push_str(&section.text[at..]);
    (out.replace("\r\n", "\n"), left)
}

/// The destination `written` in the source at `source`, written relative to
/// the directory `from`. `None` where it is to be left as written.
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
        false => {
            let mut parts: Vec<&str> = source.split('/').collect();
            parts.pop();
            for part in path.split('/') {
                match part {
                    ".." => {
                        parts.pop()?;
                    }
                    "." | "" => {}
                    other => parts.push(other),
                }
            }
            parts.join("/")
        }
    };
    if target.is_empty() {
        return None;
    }
    Some(format!("{}{rest}", shelf_index::relative(from, &target)))
}

/// Where in `raw`, the whole text of one link, the rewrite goes, and what it
/// writes. An inline link keeps its text and title and changes its
/// destination, which is matched as written, escapes and character
/// references included. A reference link is written inline. A character that
/// a destination must escape is escaped again. `None` where `raw` does not
/// hold the destination as the parse read it, which the caller names.
fn rewrite(
    raw: &str,
    link: &SectionLink,
    destination: &str,
) -> Option<(std::ops::Range<usize>, String)> {
    use headwater_doc::body::LinkForm;
    let escaped = escaped(destination);
    let wrapped = match escaped.contains([' ', '(', ')']) {
        true => format!("<{escaped}>"),
        false => escaped.clone(),
    };
    match link.form {
        LinkForm::Inline => {
            let opens = raw.rfind("](")? + 2;
            let after = &raw[opens..];
            let skip = after.len() - after.trim_start().len();
            let after = &after[skip..];
            let (skip, after) = match after.strip_prefix('<') {
                Some(inner) => (skip + 1, inner),
                None => (skip, after),
            };
            let angled = raw[opens..opens + skip].ends_with('<');
            let token = &after[..token_length(after, angled)?];
            (unescaped(token)? == link.destination).then(|| {
                let start = opens + skip;
                let replacement = match angled {
                    true => escaped,
                    false => wrapped,
                };
                (start..start + token.len(), replacement)
            })
        }
        LinkForm::Reference | LinkForm::Collapsed | LinkForm::Shortcut => {
            let bang = usize::from(raw.starts_with('!'));
            let inner = &raw[bang..];
            let text = match link.form {
                LinkForm::Reference => inner.get(1..inner.rfind("][")?)?,
                LinkForm::Collapsed => inner
                    .strip_suffix("[]")
                    .unwrap_or(inner)
                    .strip_prefix('[')?
                    .strip_suffix(']')?,
                _ => inner.strip_prefix('[')?.strip_suffix(']')?,
            };
            let image = match link.image {
                true => "!",
                false => "",
            };
            Some((0..raw.len(), format!("{image}[{text}]({wrapped})")))
        }
        LinkForm::Autolink | LinkForm::Email => None,
    }
}

/// The length of the destination token that opens `after`, the text after
/// `](` and its white space, and after `<` where `angled`: to the `>` that
/// closes an angled one, or to the white space or the unmatched `)` that ends
/// a bare one. A backslash escapes the punctuation after it. `None` where an
/// angled destination does not close on its line.
fn token_length(after: &str, angled: bool) -> Option<usize> {
    let bytes = after.as_bytes();
    let mut depth = 0usize;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' if bytes.get(i + 1).is_some_and(u8::is_ascii_punctuation) => {
                i += 2;
                continue;
            }
            b'>' if angled => return Some(i),
            b'<' | b'\n' | b'\r' if angled => return None,
            b'(' if !angled => depth += 1,
            b')' if !angled => match depth.checked_sub(1) {
                Some(less) => depth = less,
                None => return Some(i),
            },
            byte if !angled && (byte.is_ascii_whitespace() || byte.is_ascii_control()) => {
                return Some(i)
            }
            _ => {}
        }
        i += 1;
    }
    (!angled).then_some(bytes.len())
}

/// `token` as the parse reads it: each backslash escape and each numeric or
/// common named character reference replaced by its character. `None` where
/// it holds a named reference this does not know, so the link is named rather
/// than guessed at.
fn unescaped(token: &str) -> Option<String> {
    let mut out = String::new();
    let mut rest = token;
    while let Some(c) = rest.chars().next() {
        if c == '\\' {
            if let Some(next) = rest[1..].chars().next().filter(char::is_ascii_punctuation) {
                out.push(next);
                rest = &rest[1 + next.len_utf8()..];
                continue;
            }
        }
        if c == '&' {
            if let Some(end) = rest.find(';').filter(|&end| {
                end > 1
                    && rest[1..end]
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'#')
            }) {
                let name = &rest[1..end];
                let decoded = match name {
                    "amp" => Some('&'),
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    "quot" => Some('"'),
                    "apos" => Some('\''),
                    _ => {
                        let number = name.strip_prefix('#')?;
                        match number.strip_prefix(['x', 'X']) {
                            Some(hex) => u32::from_str_radix(hex, 16).ok(),
                            None => number.parse().ok(),
                        }
                        .and_then(char::from_u32)
                    }
                };
                out.push(decoded?);
                rest = &rest[end + 1..];
                continue;
            }
        }
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    Some(out)
}

/// `destination` written so that a Markdown parse reads it back: a backslash,
/// an angle bracket, and an `&` that would open a character reference are
/// escaped.
fn escaped(destination: &str) -> String {
    let mut out = String::new();
    for (at, c) in destination.char_indices() {
        let reference = c == '&' && {
            let rest = &destination[at + 1..];
            rest.find(';').is_some_and(|end| {
                end > 0
                    && rest[..end]
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'#')
            })
        };
        if matches!(c, '\\' | '<' | '>') || reference {
            out.push('\\');
        }
        out.push(c);
    }
    out
}
