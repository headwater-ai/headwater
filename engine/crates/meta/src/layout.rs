// SPDX-License-Identifier: Apache-2.0
//! The template language a shelf `layout` is written in, and the one reading
//! of it this engine carries.
//!
//! A layout names the file `headwater new` writes on a shelf:
//! `{seq:04d}-{slug}.md`, or `acme-{zone}-{seq:04d}-{slug}.md`. Each placeholder
//! is a key, and an optional padding specifier after a colon. The scanner, the
//! renderer, the padding and the slug alphabet live here, below every crate
//! that reads a layout. `headwater_scaffold` writes a name with them, `taxonomy
//! audit` and `headwater generate` read one, and `headwater_check` holds a file
//! to one (`shelf.layout.not_met`). The check cannot see `headwater_scaffold`,
//! because that crate depends on it, and a second scanner in the check would
//! be a second answer to one question about one string.
//!
//! [`matches()`] is the reverse of [`render_layout`]: given a name and the
//! values a document supplies, it answers whether the layout could have
//! written that name. It never compares the slug with a title, because the
//! slug is free after birth
//! ([HW-DR-0178](../../../../docs/decisions/0178-a-shelf-layout-is-held-where-a-control-asks-and-the-slug-is-free-after-birth.md)).

/// One piece of a shelf layout, as [`segments`] reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Segment<'a> {
    /// Characters the layout writes into every file name on its shelf.
    Literal(&'a str),
    /// A placeholder, with the padding specifier written after the colon.
    Placeholder {
        key: &'a str,
        specifier: Option<&'a str>,
    },
}

/// A layout as its pieces, in the order it writes them.
///
/// One scanner, and every reader of a layout in this engine goes through it:
/// [`render_layout`] fills the placeholders, the scaffolder asks whether one of
/// them is a facet, `taxonomy audit` asks whether the file a document sits in
/// carries the name its shelf's layout renders, and [`matches()`] holds a name
/// to it. Several scanners would be several answers to one question about one
/// string.
///
/// An opening brace that nothing closes is the rest of the layout as a literal.
/// A template somebody mistyped then renders the characters they wrote, which
/// is what the scaffolder did before this function existed.
pub fn segments(layout: &str) -> Vec<Segment<'_>> {
    let mut out = Vec::new();
    let mut rest = layout;
    while let Some(open) = rest.find('{') {
        if open > 0 {
            out.push(Segment::Literal(&rest[..open]));
        }
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            out.push(Segment::Literal(&rest[open..]));
            return out;
        };
        let placeholder = &after[..close];
        let (key, specifier) = match placeholder.split_once(':') {
            Some((key, specifier)) => (key, Some(specifier)),
            None => (placeholder, None),
        };
        out.push(Segment::Placeholder { key, specifier });
        rest = &after[close + 1..];
    }
    if !rest.is_empty() {
        out.push(Segment::Literal(rest));
    }
    out
}

/// The width a zero-padding specifier states: `4` for `04d`, and nothing for
/// any other specifier or none.
pub fn width(specifier: Option<&str>) -> Option<usize> {
    specifier
        .and_then(|s| s.strip_prefix('0'))
        .and_then(|s| s.strip_suffix('d'))
        .and_then(|s| s.parse::<usize>().ok())
}

/// A zero-padding specifier on a value, which is the one form a layout writes.
/// `02d` and `04d` are the two this repository declares, and the width is read
/// rather than assumed.
///
/// [`render_layout`] applies it to every placeholder. A value that does not
/// parse as a number comes back unchanged, and a slug that parses as one is a
/// title of digits alone. No layout of this repository writes a specifier on a
/// slug, and the uniform rule is the one a reader can predict. A number wider
/// than the width is the number itself: `12345` under `04d` is `12345`.
pub fn pad(value: &str, specifier: Option<&str>) -> String {
    let Some(width) = width(specifier) else {
        return value.to_string();
    };
    match value.parse::<u64>() {
        Ok(number) => format!("{number:0width$}"),
        Err(_) => value.to_string(),
    }
}

/// Render a layout, taking the value of each placeholder from `fill`.
///
/// `Err` carries the first placeholder that nothing filled, as the layout wrote
/// it, so a message about a hole names the characters a person will search for.
/// A layout that rendered an empty string in its place would name a file
/// nobody asked for, which is why the scaffolder refuses rather than writing
/// one and why the audit reading reports a document as unmeasured rather than
/// as a name that disagrees.
///
/// The padding is applied here rather than by the caller, so the width a layout
/// declares is read in one place. See [`pad`].
pub fn render_layout(
    layout: &str,
    fill: impl Fn(&str) -> Option<String>,
) -> Result<String, String> {
    let mut name = String::new();
    for segment in segments(layout) {
        match segment {
            Segment::Literal(text) => name.push_str(text),
            Segment::Placeholder { key, specifier } => match fill(key) {
                Some(value) => name.push_str(&pad(&value, specifier)),
                None => return Err(written(key, specifier)),
            },
        }
    }
    Ok(name)
}

/// A placeholder as the layout wrote it, braces left off.
fn written(key: &str, specifier: Option<&str>) -> String {
    match specifier {
        Some(specifier) => format!("{key}:{specifier}"),
        None => key.to_string(),
    }
}

/// A title, as the token a file name and an identifier carry.
///
/// Lower case, ASCII alphanumerics kept, every run of anything else collapsed
/// to one hyphen. The alphabet is this engine's, because [the taxonomy
/// model](../../../../docs/spec/taxonomy-model.md) states nothing about a slug
/// beyond that it is a free token, and a file name has to survive a filesystem
/// that the specification does not describe. [`is_slug`] is the same alphabet
/// read the other way.
pub fn slugify(title: &str) -> String {
    let mut slug = String::new();
    let mut pending = false;
    for character in title.chars() {
        if character.is_ascii_alphanumeric() {
            if pending && !slug.is_empty() {
                slug.push('-');
            }
            pending = false;
            slug.extend(character.to_lowercase());
        } else {
            pending = true;
        }
    }
    slug
}

/// Whether `text` is a token [`slugify`] can write: runs of lower-case ASCII
/// letters and digits, joined by one hyphen, with none at either end.
pub fn is_slug(text: &str) -> bool {
    !text.is_empty()
        && text.split('-').all(|run| {
            !run.is_empty()
                && run
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        })
}

/// What one placeholder of a layout holds a name to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Hold {
    /// The value the document supplies, padded as the layout pads it.
    Value(String),
    /// No value: the part is held only to its shape. A `0Nd` specifier asks
    /// for at least N digits, and any other part for at least one character
    /// that is not `/`.
    Open,
    /// The slug: held to the alphabet of [`slugify`] and never to a title.
    Slug,
    /// Any text that is not empty and holds no `/`, whatever the specifier
    /// says. A caller reads a name this way to find which part carries what.
    Any,
}

/// The text each placeholder of `layout` took in `name`, in layout order, as
/// `(key, specifier, text)`. `None` where no reading of the layout writes
/// `name`.
///
/// `hold` says what each placeholder is held to. A part never holds `/`, so a
/// layout that writes a folder matches a name with the same number of folders.
/// Where more than one reading writes the name, the first is returned, with
/// each part as short as the rest allows.
pub fn matches<'a>(
    layout: &'a str,
    name: &str,
    hold: impl Fn(&str) -> Hold,
) -> Option<Vec<(&'a str, Option<&'a str>, String)>> {
    let pieces = segments(layout);
    let holds: Vec<Option<Hold>> = pieces
        .iter()
        .map(|piece| match piece {
            Segment::Literal(_) => None,
            Segment::Placeholder { key, specifier } => Some(match hold(key) {
                Hold::Value(value) => Hold::Value(pad(&value, *specifier)),
                other => other,
            }),
        })
        .collect();
    let mut taken = Vec::new();
    if walk(&pieces, &holds, name, &mut taken) {
        Some(taken)
    } else {
        None
    }
}

fn walk<'a>(
    pieces: &[Segment<'a>],
    holds: &[Option<Hold>],
    rest: &str,
    taken: &mut Vec<(&'a str, Option<&'a str>, String)>,
) -> bool {
    let Some((piece, later)) = pieces.split_first() else {
        return rest.is_empty();
    };
    let (hold, holds_later) = holds.split_first().expect("one hold for each piece");
    match (piece, hold) {
        (Segment::Literal(text), _) => match rest.strip_prefix(text) {
            Some(after) => walk(later, holds_later, after, taken),
            None => false,
        },
        (Segment::Placeholder { key, specifier }, Some(Hold::Value(value))) => {
            match rest.strip_prefix(value.as_str()) {
                Some(after) => {
                    taken.push((key, *specifier, value.clone()));
                    if walk(later, holds_later, after, taken) {
                        return true;
                    }
                    taken.pop();
                    false
                }
                None => false,
            }
        }
        (Segment::Placeholder { key, specifier }, hold) => {
            let slug = matches!(hold, Some(Hold::Slug));
            let any = matches!(hold, Some(Hold::Any));
            let digits = width(*specifier).filter(|_| !slug && !any);
            // Every end a part can have, shortest first. A part never holds
            // `/`, so the candidates stop at the first one.
            let limit = rest.find('/').unwrap_or(rest.len());
            for end in (1..=limit).filter(|end| rest.is_char_boundary(*end)) {
                let part = &rest[..end];
                let shaped = match (slug, digits) {
                    (true, _) => is_slug(part),
                    (false, Some(width)) => {
                        part.len() >= width && part.bytes().all(|byte| byte.is_ascii_digit())
                    }
                    (false, None) => true,
                };
                if !shaped {
                    continue;
                }
                taken.push((key, *specifier, part.to_string()));
                if walk(later, holds_later, &rest[end..], taken) {
                    return true;
                }
                taken.pop();
            }
            false
        }
    }
}

/// The last `count` segments of a `/`-separated path, which is the part of it
/// a layout of `count` segments names. The whole path where it has fewer.
pub fn tail(path: &str, count: usize) -> &str {
    let mut start = path.len();
    for _ in 0..count {
        match path[..start].rfind('/') {
            Some(slash) => start = slash,
            None => return path,
        }
        if start == 0 {
            return path;
        }
    }
    &path[start + 1..]
}

/// The number of `/`-separated segments a layout writes.
pub fn depth(layout: &str) -> usize {
    layout.split('/').count()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seq(value: &str) -> impl Fn(&str) -> Hold + '_ {
        move |key| match key {
            "slug" => Hold::Slug,
            "seq" => Hold::Value(value.to_string()),
            _ => Hold::Open,
        }
    }

    #[test]
    fn a_name_new_writes_matches_and_a_wrong_number_does_not() {
        let layout = "acme-{seq:04d}-{slug}.md";
        assert!(matches(layout, "acme-0097-a-file.md", seq("97")).is_some());
        assert!(matches(layout, "acme-0098-x.md", seq("97")).is_none());
        assert!(matches(layout, "acme-12-short.md", seq("12")).is_none());
        assert!(matches(layout, "acme-00012-x.md", seq("12")).is_none());
    }

    #[test]
    fn a_number_wider_than_its_pad_is_the_number() {
        assert_eq!(pad("12345", Some("04d")), "12345");
        assert!(matches("{seq:04d}-{slug}.md", "12345-wide.md", seq("12345")).is_some());
    }

    #[test]
    fn the_slug_is_held_to_its_alphabet_and_to_nothing_else() {
        let layout = "{seq:04d}-{slug}.md";
        assert!(matches(layout, "0001-any-words-at-all.md", seq("1")).is_some());
        assert!(matches(layout, "0001-Under_Score.md", seq("1")).is_none());
        assert!(matches(layout, "0001-trailing-.md", seq("1")).is_none());
        assert!(matches(layout, "0001--double.md", seq("1")).is_none());
        assert!(matches(layout, "0001-.md", seq("1")).is_none());
    }

    #[test]
    fn an_open_number_is_held_to_its_width() {
        let open = |key: &str| match key {
            "slug" => Hold::Slug,
            _ => Hold::Open,
        };
        let layout = "{seq:04d}-{slug}.md";
        assert!(matches(layout, "0098-x.md", open).is_some());
        assert!(matches(layout, "98-x.md", open).is_none());
        assert!(matches(layout, "x098-x.md", open).is_none());
    }

    #[test]
    fn a_part_does_not_cross_a_folder() {
        let layout = "{zone}/{seq:04d}-{slug}.md";
        let hold = |key: &str| match key {
            "slug" => Hold::Slug,
            "zone" => Hold::Value("north".to_string()),
            _ => Hold::Value("11".to_string()),
        };
        assert!(matches(layout, "north/0011-a.md", hold).is_some());
        assert!(matches(layout, "south/0011-a.md", hold).is_none());
        assert!(matches("{slug}.md", "a/b.md", |_| Hold::Slug).is_none());
    }

    #[test]
    fn the_tail_is_the_last_segments() {
        assert_eq!(tail("docs/zoned/north/0011-a.md", 2), "north/0011-a.md");
        assert_eq!(tail("docs/zoned/north/0011-a.md", 1), "0011-a.md");
        assert_eq!(tail("a.md", 2), "a.md");
        assert_eq!(depth("{zone}/{seq:04d}-{slug}.md"), 2);
    }

    #[test]
    fn the_captures_name_each_part() {
        let open = |key: &str| match key {
            "slug" => Hold::Slug,
            _ => Hold::Open,
        };
        let taken =
            matches("acme-{seq:04d}-{slug}.md", "acme-0098-x.md", open).expect("the shape holds");
        assert_eq!(
            taken,
            vec![
                ("seq", Some("04d"), "0098".to_string()),
                ("slug", None, "x".to_string())
            ]
        );
    }
}
