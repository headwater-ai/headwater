// SPDX-License-Identifier: Apache-2.0
//! The arguments that a verb refuses and does not print, because each can be a
//! signed address (#2701, #2719, #2735, #2760).
//!
//! **One rule covers every verb.** [`read_the_line`] collects the values of
//! the command line that can be a signed address, and [`without_addresses`]
//! replaces each one in a text before the text goes to standard error. It also
//! replaces each run of eight letters and digits of the credential, whatever is
//! between them and in any case, because a verb can print a value in a form of
//! its own, such as the slug of a title. Every writer of standard error in this
//! crate calls it, so a verb that is written later is covered with no edit here. The other rules are older, and each
//! decides where it is called.
//!
//! Two of those are about a path. [`other_scheme`] is about `taxonomy vendor`
//! alone, and it reads the text of the argument. [`not_shown`] is about each verb that
//! reads a path where a person can paste an address, which are `taxonomy
//! vendor`, `taxonomy diff`, `taxonomy migrate`, `taxonomy publish`,
//! `releases --index` and, for `--root`, each verb but the few that read
//! none. It also reads the disk, because the disk is what tells a real path from an
//! address with a mistyped scheme: a real path has something at it.
//!
//! `vendor` takes a directory or an `https://` location. An argument with
//! another scheme, such as `ftp://h/a?sig=...`, was read as a path, and a
//! message about a path prints the path whole. The query of a signed address
//! is a credential, so such an argument is refused before any path is read,
//! and the refusal prints the scheme alone.
//!
//! The text of an argument that is not a path gets [`shown`], which reads no
//! disk: a word that is no verb, a name, a range, and through
//! [`refused_by_the_parser`] each value that `clap` refuses. [`before_the_verb`]
//! is the one place that decides for `--root` and the flags of `publish`.
//!
//! This module is in the library and not in `main.rs`, and it calls nothing
//! in `headwater-fetch`, so the build without the `fetch` feature refuses the
//! same arguments with the same line.

use std::borrow::Cow;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use clap::error::{ContextKind, ContextValue};
use headwater_check::paint::visible;
use headwater_resolve::assembly::recipe_directory;

use crate::{TaxonomyWord, Verb};

/// What a refusal prints in place of a value that can be a signed address.
const NOT_SHOWN: &str = "[not shown]";

/// The scheme of an argument that is an address with a scheme other than
/// `http` or `https`, or `None` where the argument is a path or a location
/// that `vendor` takes.
///
/// An argument is an address when the text before its first `://` is not
/// empty, holds no `/` and no `\`, and is not one ASCII letter. `./ftp://h/a`
/// and `dir/ftp://h/a` stay paths, and so does `C://dir`, which is a spelling
/// of a Windows path. The text is not held to the grammar of a scheme, because
/// `ht<U+200F>tp://h/x?sig=...` is an address that somebody signed and not a
/// directory.
#[must_use]
pub fn other_scheme(argument: &str) -> Option<&str> {
    let (scheme, _) = argument.split_once("://")?;
    let one_letter = scheme.len() == 1 && scheme.starts_with(|c: char| c.is_ascii_alphabetic());
    if scheme.is_empty()
        || scheme.contains(['/', '\\'])
        || one_letter
        || scheme.eq_ignore_ascii_case("https")
        || scheme.eq_ignore_ascii_case("http")
    {
        return None;
    }
    Some(scheme)
}

/// The refusal of an argument that [`other_scheme`] names or that
/// [`not_shown`] refuses, or `None` for an argument that `vendor` reads. An
/// `http://` or `https://` argument is a location, and it is never a path here.
///
/// The line for another scheme prints the scheme alone, and only one that
/// holds nothing but ASCII letters, digits, `+`, `-` and `.`. So no part of
/// the argument that can be a credential, or that can move the line on a
/// terminal, reaches a stream.
#[must_use]
pub fn refusal(argument: &str) -> Option<String> {
    let Some(scheme) = other_scheme(argument) else {
        if is_location(argument) {
            return None;
        }
        return not_shown(
            argument.as_ref(),
            "`taxonomy vendor` takes a directory or an `https://` location",
        );
    };
    let plain = scheme
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'));
    let has = if plain {
        format!("the scheme `{scheme}`")
    } else {
        "another scheme".to_string()
    };
    Some(format!(
        "`taxonomy vendor` takes a directory or an `https://` location, and this argument has \
         {has}. Fetch the artifact by other means, unpack it, and pass the directory. To pass a \
         directory whose name holds `://`, open the path with `./`"
    ))
}

/// Whether the argument opens with `http://` or `https://` in any case. This
/// is `headwater_fetch::is_location`, which the build without the `fetch`
/// feature does not have.
fn is_location(argument: &str) -> bool {
    argument.split_once("://").is_some_and(|(scheme, _)| {
        scheme.eq_ignore_ascii_case("https") || scheme.eq_ignore_ascii_case("http")
    })
}

/// The refusal of an argument that a verb reads as a path, where nothing
/// opens at it and it can be a signed address. `None` where the verb goes on
/// and can name the path in full.
///
/// `takes` is the first sentence of the line with no full stop, and it says
/// what the verb takes. The line prints no part of the argument, and it prints
/// the kind of the I/O error and not its text. A caller that takes a location
/// handles it first.
#[must_use]
pub fn not_shown(argument: &Path, takes: &str) -> Option<String> {
    if !can_be_signed(&argument.to_string_lossy()) {
        return None;
    }
    let kind = std::fs::metadata(argument).err()?.kind();
    Some(format!(
        "{takes}. Nothing opens at this argument ({kind}). The argument is not shown, because an \
         address can hold a credential. To have a path named in full, open the path with `./`"
    ))
}

/// Whether the text of an argument can hold a credential of an address: a
/// query, a fragment, or user information.
///
/// An argument that opens with an explicit path form cannot: `./`, `../`,
/// `.\`, `..\`, `\`, or one `/` that no second `/` follows. A person who types
/// one of these means a path.
///
/// User information with a password is a `:` before the last `@`. The `:` of a drive, as in `C:\x@1`, does not count. A drive is one
/// ASCII letter, `:` and then a separator, so `u:PW@h/a` has a password.
///
/// User information with no `:` is an `@` with text before it in the place of
/// a host: the first segment where a separator ends it, or the segment after
/// the first `//`, which needs no separator after it. So `dist/@acme/pkg@1.2`
/// has none. `TOKEN@h`, `dir/TOKEN@h/a` and `x:/TOKEN@h/a` have none either,
/// because each is also the form of an ordinary path, and
/// `docs/interfaces/headwater-taxonomy.md` says so.
fn can_be_signed(argument: &str) -> bool {
    if opens_as_a_path(argument) {
        return false;
    }
    let after_drive = match argument.as_bytes() {
        [letter, b':', b'/' | b'\\', ..] if letter.is_ascii_alphabetic() => &argument[2..],
        _ => argument,
    };
    let separators = ['/', '\\'];
    let first = argument.split_once(separators).map(|(first, _)| first);
    let host = argument.split_once("//").map(|(_, rest)| {
        let rest = rest.trim_start_matches('/');
        rest.split_once(separators).map_or(rest, |(host, _)| host)
    });
    argument.contains(['?', '#'])
        || after_drive
            .rsplit_once('@')
            .is_some_and(|(before, _)| before.contains(':'))
        || [first, host]
            .into_iter()
            .flatten()
            .any(|segment| segment.rfind('@').is_some_and(|at| at > 0))
}

/// Whether an argument opens with an explicit path form, which
/// [`can_be_signed`] lists.
fn opens_as_a_path(argument: &str) -> bool {
    ["./", "../", ".\\", "..\\", "\\"]
        .iter()
        .any(|form| argument.starts_with(form))
        || (argument.starts_with('/') && !argument.starts_with("//"))
}

/// The text of an argument that is not a path as a refusal prints it: the text
/// itself, or `[not shown]` where it can be a signed address.
#[must_use]
pub fn shown(text: &str) -> &str {
    match can_be_signed(text) {
        true => NOT_SHOWN,
        false => text,
    }
}

/// The first of the words that no verb took, as a refusal prints it.
#[must_use]
pub fn first_word(words: &[String]) -> &str {
    words.first().map_or("", |word| shown(word))
}

/// The text that `clap` renders for a refusal, with `[not shown]` in place of
/// each value that it refused and that can be a signed address.
///
/// The replacement is over the whole text, because a `tip:` line repeats the
/// value. It is before `clap` drops the escape sequences of the text and
/// before a caller splits it into lines, because either one breaks a value
/// that holds an escape or a newline into parts that no search finds.
#[must_use]
pub fn refused_by_the_parser(error: &clap::Error) -> String {
    let mut text = error.render().ansi().to_string();
    for (kind, value) in error.context() {
        if let (
            ContextKind::InvalidArg | ContextKind::InvalidValue | ContextKind::InvalidSubcommand,
            ContextValue::String(value),
        ) = (kind, value)
        {
            if can_be_signed(value) {
                text = text.replace(value.as_str(), NOT_SHOWN);
            }
        }
    }
    clap::builder::StyledStr::from(text).to_string()
}

/// How many letters and digits in a row of a credential no message prints.
const PIECE: usize = 8;

/// What [`without_addresses`] replaces.
static ADDRESSES: OnceLock<Addresses> = OnceLock::new();

/// Collect the values of this command line that can be a signed address and
/// that nothing is at. Until this runs, [`without_addresses`] changes nothing.
///
/// `main` calls it after the parse and before a verb runs, or before it prints
/// a refusal of the parser, which has read no `--root`. Whether something is
/// at a value is decided here and not where a text is written, because a verb
/// can make a directory at the value and then fail.
pub fn read_the_line(root: &Path) {
    let words = std::env::args_os().skip(1);
    let words: Vec<String> = words.map(|w| w.to_string_lossy().into_owned()).collect();
    let opens = |path: &str| Path::new(path).exists() || root.join(path).exists();
    let _ = ADDRESSES.set(addresses(&words, opens));
}

/// `text` as it goes to standard error, with `[not shown]` in place of each
/// value that [`read_the_line`] collected.
#[must_use]
pub fn without_addresses(text: &str) -> Cow<'_, str> {
    match ADDRESSES.get() {
        Some(found) => Cow::Owned(found.replaced(text)),
        None => Cow::Borrowed(text),
    }
}

/// Print a refusal of a module of this library on standard error, as `main`
/// prints its own.
pub fn complain(why: &str) {
    use crate::paint::{paint, stderr_color, Role};
    let why = paint(Role::Error, why, stderr_color());
    eprintln!("headwater: {}", without_addresses(&why));
}

/// The values of `words` that can be a signed address, where `opens` finds
/// nothing at the value.
///
/// A word is a value, and so is each half of `--name=value` or `facet=value`.
/// A word that names a path has no halves to read, and neither has one that
/// gives such a path to a plain key: `--from=./no?x` is named as `./no?x` is.
fn addresses(words: &[String], opens: impl Fn(&str) -> bool) -> Addresses {
    // `docs/x.md#heading` names a place in a document that is there.
    let in_a_document = |value: &str| {
        value
            .split_once('#')
            .is_some_and(|(path, _)| !path.is_empty() && !path.contains(['?', '@']) && opens(path))
    };
    let named = |value: &str| opens_as_a_path(value) || opens(value) || in_a_document(value);
    let plain = |key: &str| {
        key.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
    };
    let mut found = Addresses::default();
    for word in words {
        let halves = word.split_once('=');
        if named(word) || halves.is_some_and(|(key, value)| plain(key) && named(value)) {
            continue;
        }
        let (key, value) = halves.unwrap_or_default();
        for value in [word, key, value] {
            if can_be_signed(value) && !named(value) {
                found.add(value);
            }
        }
    }
    found
}

/// The words of a value. A line end does not part two words, because a pasted
/// address can be wrapped.
fn words_of(value: &str) -> impl Iterator<Item = &str> {
    value.split(parts_words)
}

fn parts_words(c: char) -> bool {
    c.is_whitespace() && !matches!(c, '\n' | '\r')
}

/// The text of one word that can be a credential: what follows its first `?`
/// or `#`, and what comes before its `@` where that can be user information. A
/// scheme that `://` ends is no part of that, because a refusal can name it.
fn credentials(word: &str) -> impl Iterator<Item = &str> {
    let mark = word.find(['?', '#']);
    let user = match word.rsplit_once('@') {
        Some((before, _)) if before.contains(':') => Some(before),
        _ => Some(&word[..mark.unwrap_or(word.len())])
            .filter(|path| can_be_signed(path))
            .and_then(|path| path.rsplit_once('@'))
            .map(|(before, _)| before),
    };
    let user = user.map(|before| match before.split_once("://") {
        Some((scheme, rest)) if !scheme.contains(['/', '\\']) => rest,
        _ => before,
    });
    mark.map(|at| &word[at + 1..]).into_iter().chain(user)
}

/// The letters and digits of `text` in lower case, each with the place in
/// `text` of the character that it is from. One character can give two.
fn letters(text: &str) -> impl Iterator<Item = (char, Range<usize>)> + '_ {
    text.char_indices().flat_map(|(at, c)| {
        let place = at..at + c.len_utf8();
        c.to_lowercase()
            .filter(|lower| lower.is_alphanumeric())
            .map(move |lower| (lower, place.clone()))
    })
}

/// The forms of `value` that are replaced as text: whole, one line of it, one
/// segment that holds a part of the credential, or one side of a `?` or a `#`,
/// and each of those as a path or with its control characters as text.
///
/// Each segment after the first `?` or `#` holds a part of it, and so does each
/// segment of a password that holds a `/`. `new --directory` names one alone.
/// Such a part has four bytes or more, because a shorter one is an ordinary
/// word: the `a` of `x?s://h/a` would hide the article in a message.
///
/// A verb splits an anchor at its first or its last `#` and prints the region
/// alone, or the path alone. The text after a mark is a credential by itself,
/// but not where white space follows the mark, as in the title `C# decisions`.
/// The text before one is a part only where it can be a signed address too.
///
/// This list need not be complete. [`Addresses`] finds a piece of eight letters
/// and digits in any form, and this list is for a shorter value or part.
fn spellings(value: &str) -> BTreeSet<String> {
    let mut parts: Vec<&str> = vec![value];
    parts.extend(value.lines());
    // A `\` ends a segment on one host and is a character of it on another.
    let segments = value.split('/').chain(value.split(['/', '\\']));
    parts.extend(segments.filter(|segment| segment.contains(['?', '#', '@'])));
    let mut inner: Vec<&str> = Vec::new();
    for word in words_of(value) {
        let query = word.split_once(['?', '#']).map(|(_, after)| after);
        let password = word
            .rsplit_once('@')
            .and_then(|(before, _)| before.split_once(':'))
            .map(|(_, after)| after);
        for credential in [query, password].into_iter().flatten() {
            inner.extend(credential.split('/'));
            inner.extend(credential.split(['/', '\\']));
        }
    }
    let marks = ['?', '#'].map(|mark| [value.find(mark), value.rfind(mark)]);
    for at in marks.into_iter().flatten().flatten() {
        inner.extend(Some(&value[at + 1..]).filter(|after| !after.starts_with(parts_words)));
        parts.extend(Some(&value[..at]).filter(|before| can_be_signed(before)));
    }
    parts.extend(inner.into_iter().filter(|part| part.len() >= 4));
    let mut found = BTreeSet::new();
    for part in parts.into_iter().flat_map(|part| [part, part.trim()]) {
        let path: PathBuf = Path::new(part).components().collect();
        let path = path.to_string_lossy().into_owned();
        for form in [
            part.to_string(),
            part.replace('\\', "/"),
            // Windows joins the segments with `\`, and a message prints `/`.
            path.replace('\\', "/"),
            path,
        ] {
            found.insert(visible(&form).into_owned());
            // `visible` escapes a `::` at the start of a text alone.
            found.insert(visible(&format!(" {form}")).trim_start().to_string());
            found.insert(crate::releases::escaped(&form));
            found.insert(form.escape_debug().to_string());
            found.insert(form);
        }
    }
    found
}

/// What no text on standard error prints.
#[derive(Default)]
struct Addresses {
    /// Each of [`spellings`] under its first bytes, which are [`PIECE`] or all
    /// of them, so that a long message is read once and not once for each.
    spellings: HashMap<Vec<u8>, BTreeSet<String>>,
    /// The lengths of those keys.
    lengths: BTreeSet<usize>,
    /// Each run of [`PIECE`] letters and digits of each credential.
    pieces: HashSet<[char; PIECE]>,
}

impl Addresses {
    fn add(&mut self, value: &str) {
        for spelling in spellings(value) {
            // A mark alone, such as the `?` of a question, is in ordinary text.
            if spelling.contains(char::is_alphanumeric) {
                let start = &spelling.as_bytes()[..spelling.len().min(PIECE)];
                self.lengths.insert(start.len());
                let same = self.spellings.entry(start.to_vec()).or_default();
                same.insert(spelling);
            }
        }
        for credential in words_of(value).flat_map(credentials) {
            let all: Vec<char> = letters(credential).map(|(c, _)| c).collect();
            // A slug drops each letter that is not ASCII.
            let ascii: Vec<char> = all.iter().copied().filter(char::is_ascii).collect();
            for kept in [all, ascii] {
                let runs = kept.windows(PIECE);
                self.pieces
                    .extend(runs.map(|run| std::array::from_fn(|n| run[n])));
            }
        }
    }

    /// `text` with one `[not shown]` in place of each stretch that a spelling
    /// or a piece covers. Two that overlap are one stretch.
    fn replaced(&self, text: &str) -> String {
        let mut covered = self.spelled(text);
        covered.extend(self.in_pieces(text));
        covered.sort_by_key(|place| place.start);
        let (mut out, mut from) = (String::new(), 0);
        for place in covered {
            if place.start >= from {
                out.push_str(&text[from..place.start]);
                out.push_str(NOT_SHOWN);
            }
            from = from.max(place.end);
        }
        out.push_str(&text[from..]);
        out
    }

    /// Where a spelling is in `text`: the longest one at each place.
    ///
    /// A spelling under eight bytes counts only where no letter or digit
    /// adjoins it. Without that, the task `fix #27` breaks `(#2735)` in a
    /// message. A longer one counts everywhere, because a miss prints a
    /// credential.
    fn spelled(&self, text: &str) -> Vec<Range<usize>> {
        let adjoins = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
        let mut found: Vec<Range<usize>> = Vec::new();
        for (at, _) in text.char_indices() {
            let rest = &text[at..];
            let keys = self
                .lengths
                .iter()
                .filter_map(|n| rest.as_bytes().get(..*n));
            let ends = keys
                .filter_map(|key| self.spellings.get(key))
                .flatten()
                .filter(|spelling| rest.starts_with(spelling.as_str()))
                .map(|spelling| at + spelling.len())
                .filter(|end| {
                    end - at >= 8
                        || !(adjoins(text[..at].chars().next_back())
                            || adjoins(text[*end..].chars().next()))
                });
            if let Some(end) = ends.max() {
                found.push(at..end);
            }
        }
        found
    }

    /// Where a word of `text` has [`PIECE`] letters and digits in a row that a
    /// credential has too, whatever other characters are between them. So a
    /// slug, another case or an escape of a mark does not hide them from this.
    fn in_pieces(&self, text: &str) -> Vec<Range<usize>> {
        let mut found = Vec::new();
        let mut start = 0;
        for word in text.split_inclusive(char::is_whitespace) {
            let kept: Vec<(char, Range<usize>)> = letters(word).collect();
            for run in kept.windows(PIECE) {
                let piece: [char; PIECE] = std::array::from_fn(|n| run[n].0);
                if self.pieces.contains(&piece) {
                    found.push(start + run[0].1.start..start + run[PIECE - 1].1.end);
                }
            }
            start += word.len();
        }
        found
    }
}

/// The refusal of `--root` or of a flag of `taxonomy publish` that can be a
/// signed address, decided before the verb reads or removes anything.
///
/// A verb that reads no root does not refuse one. `hook` is the reason that
/// this is a list: a hook that fails stops a session. A new verb is not on the
/// list, so its root is guarded until somebody puts it here. `derived` is not
/// on it: it asks git about the root, and the error of git names the root.
#[must_use]
pub fn before_the_verb(root: &Path, verb: &Verb) -> Option<String> {
    let reads_no_root = matches!(
        verb,
        Verb::Hook { .. }
            | Verb::Help { .. }
            | Verb::Completions { .. }
            | Verb::Releases(_)
            | Verb::Json { .. }
            | Verb::MergeDriver { .. }
            | Verb::Other(_)
    );
    if !reads_no_root {
        if let Some(why) = not_shown(root, "`--root` takes the path of a repository") {
            return Some(why);
        }
    }
    match verb {
        Verb::Taxonomy {
            word:
                Some(TaxonomyWord::Publish {
                    package,
                    from,
                    assembly,
                    ..
                }),
        } => publish(package.as_deref(), from.as_deref(), assembly.as_deref()),
        _ => None,
    }
}

/// The refusal of the three flags of `publish` that name what it reads.
///
/// A package is a name, and no name that `package.yml` can declare is one that
/// [`can_be_signed`] accepts, so no package is lost. A recipe that is named
/// and not located by a path can be a directory such as `x#1`, so it is tried,
/// and [`without_the_recipe`] reads the refusal.
fn publish(package: Option<&str>, from: Option<&Path>, assembly: Option<&str>) -> Option<String> {
    if package.is_some_and(can_be_signed) {
        return Some(
            "`--package` takes the name of a package, which holds ASCII letters, digits, `.`, \
             `-`, `_` and `/` alone. The argument is not shown, because an address can hold a \
             credential"
                .to_string(),
        );
    }
    from.and_then(|path| not_shown(path, "`--from` takes the directory of a package"))
        .or_else(|| {
            let recipe = recipe_directory(assembly?)?;
            not_shown(
                &recipe,
                "`--assembly` takes the name of a recipe or the path of its directory",
            )
        })
}

/// The errors of a publish that failed, with `[not shown]` in place of a bare
/// recipe name that can be a signed address. A path is unchanged, because
/// [`before_the_verb`] refused one that nothing opens at.
#[must_use]
pub fn without_the_recipe(errors: &str, assembly: Option<&str>) -> String {
    match assembly {
        Some(name) if can_be_signed(name) && recipe_directory(name).is_none() => {
            errors.replace(name, NOT_SHOWN)
        }
        _ => errors.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        addresses, can_be_signed, first_word, not_shown, other_scheme, refusal,
        refused_by_the_parser, shown, without_the_recipe,
    };

    #[test]
    fn an_argument_with_a_query_a_fragment_or_user_information_can_be_signed() {
        for argument in [
            "https:/h/a?sig=SEC",
            "https:h/a#SEC",
            "//h/a?sig=SEC",
            "//u:SEC@h/a",
            "h/a?sig=SEC",
            "?",
            "#",
            "C:/dir?sig=SEC",
            "x://h/a#SEC",
            "https:/u:SEC@h/a",
            "https:/SEC@h/a",
            "u:SEC@h/a",
            "1:/SEC@h/a",
            "u:a@b@h",
            "u@b.test:SEC@h/a",
            "C:/x:SEC@h",
            ".h/a?sig=SEC",
            "\u{e9}:SEC@h/a",
            // User information with no `:`, before a separator or after `//`.
            "SEC@h/a",
            "SEC@h\\a",
            "SEC@h/a//b",
            "x://SEC@h/a//b",
            "@SEC@h/a",
            "x://SEC@h/a",
            "x://SEC@h",
            "x:///SEC@h/a",
            "//SEC@h/a",
            "https//SEC@h/a",
            "dir/x://SEC@h/a",
            // The cost: each of these is also a path, and `./` names it.
            "pkg@1.2/dir",
            "dir//pkg@1.2",
            "C://x@1/y",
        ] {
            assert!(can_be_signed(argument), "{argument:?}");
        }
    }

    #[test]
    fn an_explicit_path_and_a_path_with_no_mark_of_an_address_cannot() {
        for argument in [
            "",
            "/",
            "dir",
            "absent.json",
            "ftp:/h/a",
            "C://dir",
            "dist/@acme/pkg@1.2",
            "pkg@1.2:x",
            "C:\\x@1",
            "z:/x@1",
            "./no?x",
            "../no#x",
            ".\\no?x",
            "..\\no?x",
            "\\\\?\\C:\\x",
            "/no?x",
            "/u:x@h",
            "@acme/pkg",
            "@acme",
            "//@acme/pkg",
            "pkg@1.2",
            "C:\\x@1\\y",
            "z:/x@1/y",
            "./TOKEN@h/a",
            "/x@1/y",
            // An address and an ordinary path have each of these forms, so the
            // contract says that a verb can print them.
            "TOKEN@h",
            "dir/TOKEN@h/a",
            "x:/TOKEN@h/a",
        ] {
            assert!(!can_be_signed(argument), "{argument:?}");
        }
    }

    /// The whole line is compared, so a part of the argument that reaches it
    /// by any route fails the case. The path is under a directory that does
    /// not exist, and `#` is legal in a file name on every host, so the kind
    /// of the error is the same everywhere.
    #[test]
    fn the_line_for_an_absent_argument_prints_no_part_of_it() {
        assert_eq!(
            not_shown("no-such-directory/a#SEC".as_ref(), "`x` takes a file"),
            Some(format!(
                "`x` takes a file. Nothing opens at this argument ({}). The argument is not shown, \
                 because an address can hold a credential. To have a path named in full, open the \
                 path with `./`",
                std::io::ErrorKind::NotFound
            ))
        );
        assert_eq!(not_shown("no-such-directory/a".as_ref(), "x"), None);
    }

    /// A link to nothing has nothing at it, because no verb can open it.
    #[cfg(unix)]
    #[test]
    fn a_link_that_leads_nowhere_is_an_absent_path() {
        struct Link(std::path::PathBuf);
        impl Drop for Link {
            fn drop(&mut self) {
                let _ = std::fs::remove_file(&self.0);
            }
        }
        // The working directory of a unit test is the crate, and an absolute
        // path is explicit, so the link is named by a path that climbs to `/`.
        let link = Link(std::env::temp_dir().join(format!("hw-link-{}#x", std::process::id())));
        std::os::unix::fs::symlink("no-such-target", &link.0).expect("the link is made");
        let relative = format!("src/{}{}", "../".repeat(40), link.0.display());
        assert!(not_shown(relative.as_ref(), "x").is_some());
    }

    #[test]
    fn an_address_with_another_scheme_is_named_by_its_scheme() {
        for (argument, scheme) in [
            ("ftp://h/a?sig=SEC", "ftp"),
            ("FTP://h/a", "FTP"),
            ("s3://b/k?X-Amz-Signature=SEC", "s3"),
            ("file:///tmp/x", "file"),
            ("git+ssh-2.0://u:PW@h/a", "git+ssh-2.0"),
            ("1://h/a", "1"),
            ("\u{e9}://h/a", "\u{e9}"),
            ("ht\u{200f}tp://h/x?sig=SEC", "ht\u{200f}tp"),
            ("f?SEC://h/a", "f?SEC"),
            ("httpss://h/a", "httpss"),
            ("ftp://h/a://b", "ftp"),
        ] {
            assert_eq!(other_scheme(argument), Some(scheme), "{argument:?}");
        }
    }

    #[test]
    fn a_path_and_a_location_that_vendor_takes_have_no_other_scheme() {
        for argument in [
            "dir",
            "./ftp://h/a",
            "dir/ftp://h/a",
            "dir\\ftp://h/a",
            "/tmp/a://b",
            "C://dir",
            "z://dir",
            "://dir",
            "ftp:/h/a",
            "ftp:h",
            "https://h/a?sig=SEC",
            "HTTPS://h/a",
            "http://127.0.0.1/a",
            "HtTp://127.0.0.1/a",
        ] {
            assert_eq!(other_scheme(argument), None, "{argument:?}");
            assert_eq!(refusal(argument), None, "{argument:?}");
        }
    }

    /// The whole line is compared, so a part of the argument that reaches it
    /// by any route fails the case.
    #[test]
    fn the_refusal_prints_a_plain_scheme_and_no_other_part_of_the_argument() {
        let line = |has: &str| {
            format!(
                "`taxonomy vendor` takes a directory or an `https://` location, and this \
                 argument has {has}. Fetch the artifact by other means, unpack it, and pass the \
                 directory. To pass a directory whose name holds `://`, open the path with `./`"
            )
        };
        for (argument, has) in [
            ("ftp://u:PW@h/a?sig=SEC#FRAG", "the scheme `ftp`"),
            ("git+ssh-2.0://u:PW@h/a", "the scheme `git+ssh-2.0`"),
            ("Az09+-.://h/a", "the scheme `Az09+-.`"),
            ("1://h/a?sig=SEC", "the scheme `1`"),
            ("ht\u{200f}tp://h/x?sig=SEC", "another scheme"),
            ("ft\u{e9}://h/a", "another scheme"),
            ("f_p://h/a", "another scheme"),
            ("f?SEC://h/a", "another scheme"),
            ("f SEC://h/a", "another scheme"),
            ("f\u{1b}[31m://h/a", "another scheme"),
            ("f@p://h/a", "another scheme"),
        ] {
            assert_eq!(refusal(argument), Some(line(has)), "{argument:?}");
        }
    }

    #[test]
    fn a_word_is_shown_unless_it_can_be_signed() {
        assert_eq!(shown("chekc"), "chekc");
        assert_eq!(shown("h/a?sig=SEC"), "[not shown]");
        assert_eq!(first_word(&[]), "");
        assert_eq!(first_word(&["SEC@h/a".to_string()]), "[not shown]");
        assert_eq!(first_word(&["a".to_string(), "b".to_string()]), "a");
    }

    /// `clap` offers a tip that repeats an option it does not know, and it
    /// drops an escape sequence that the option holds.
    #[test]
    fn a_refusal_of_the_parser_holds_the_value_nowhere() {
        let told = |argument: &str| {
            let error = crate::command()
                .try_get_matches_from(["headwater", "explain", argument])
                .expect_err("`explain` has no such option");
            refused_by_the_parser(&error)
        };
        let ordinary = told("--nosuch");
        assert_eq!(ordinary.matches("--nosuch").count(), 3, "{ordinary}");
        for argument in ["--h/a?SEC", "--SEC@h/a", "--h/\u{1b}[31ma\n?SEC"] {
            let text = told(argument);
            assert!(!text.contains("SEC"), "{argument:?}:\n{text}");
            assert!(!text.contains("h/"), "{argument:?}:\n{text}");
            assert_eq!(text.matches("[not shown]").count(), 3, "{text}");
        }
        // No level of this grammar refuses an unknown word in `clap` today, so
        // the kind is held over a grammar that does.
        let error = clap::Command::new("x")
            .subcommand(clap::Command::new("a"))
            .try_get_matches_from(["x", "SEC@h/a"])
            .expect_err("`x` has no such word");
        assert_eq!(error.kind(), clap::error::ErrorKind::InvalidSubcommand);
        let text = refused_by_the_parser(&error);
        assert!(text.contains("[not shown]"), "{text}");
        assert!(!text.contains("SEC"), "{text}");
    }

    #[test]
    fn the_errors_of_a_publish_hold_no_recipe_name_that_can_be_signed() {
        let errors = "assembly `x#SEC` is not a directory";
        for (assembly, text) in [
            (Some("x#SEC"), "assembly `[not shown]` is not a directory"),
            (Some("x"), errors),
            (None, errors),
        ] {
            assert_eq!(without_the_recipe(errors, assembly), text);
        }
        // A `:` with no `@` after it is not a mark of an address.
        let colon = "assembly `a:b` is not a directory";
        assert_eq!(without_the_recipe(colon, Some("a:b")), colon);
        // A path that something is at is named in full.
        let path = "a `./x#SEC` b";
        assert_eq!(without_the_recipe(path, Some("./x#SEC")), path);
    }

    /// `text` where `words` are the command line and nothing opens but
    /// `docs/x.md`, `r#1=2` and `r?1`.
    fn hidden(words: &[&str], text: &str) -> String {
        let words: Vec<String> = words.iter().map(|word| (*word).to_string()).collect();
        let found = addresses(&words, |path| matches!(path, "docs/x.md" | "r#1=2" | "r?1"));
        found.replaced(text)
    }

    /// Each row is what a message prints for the value, and no part of the
    /// value is left. Every row but the first is a spelling that a search for
    /// the typed text misses.
    #[test]
    fn each_spelling_of_an_address_is_replaced() {
        for (word, printed) in [
            ("h/a?sig=SEC", "h/a?sig=SEC"),
            ("h/\na?SEC", "a?SEC"),
            ("h/a?sig=\nSEC", "SEC"),
            ("h/\u{1b}a?SEC", "h/\\x1ba?SEC"),
            ("h/\u{1b}a?SEC", "h/\\u{1b}a?SEC"),
            ("h/\u{202e}a?SEC", "h/\\u{202e}a?SEC"),
            ("h/a\"?SEC", "h/a\\\"?SEC"),
            ("::h/a?\tSEC", "\\x3a:h/a?\\tSEC"),
            ("::h/a?\u{1b}SEC", "::h/a?\\x1bSEC"),
            ("h/a?\tSEC", "h/a?\\u{9}SEC"),
            ("h\\a?SEC", "h/a?SEC"),
            ("h\\a//b?SEC", "h/a//b?SEC"),
            ("x://h//a/./b?sig=SEC", "x:/h/a/b?sig=SEC"),
            ("h//b\\a?sig=SEC", "h/b/a?sig=SEC"),
            // The path as this host writes it.
            match cfg!(windows) {
                true => ("h//b/a?sig=SEC", "h\\b\\a?sig=SEC"),
                false => ("h//b\\a?sig=SEC", "h/b\\a?sig=SEC"),
            },
            ("h/a?sig=SEC/", "h/a?sig=SEC"),
            ("h/a?sig=SEC", "a?sig=SEC"),
            ("h/a?s=1\\sig=SEC", "a?s=1\\sig=SEC"),
            (" h/a?SECR ", "h/a?SECR"),
            ("h/a#t=b/x*SEC/c", "x*SEC"),
            ("h/a?s=b/x*SEC", "x*SEC"),
            ("h/a?s=b/x\\SEC", "x\\SEC"),
            ("h\\a?s=b\\x*SEC", "x*SEC"),
            ("x:/u:b/SEC*/c@h/a", "SEC*"),
            ("x:/u:b/SEC*/c:d@h/a", "SEC*"),
            ("h/a?x=1#SECR", "SECR"),
            ("h/a?sig=SEC", "sig=SEC"),
            ("h/a?x=1#b#SECR", "SECR"),
            ("h/a?x=1#b#SEC", "b#SEC"),
            ("h/a#SEC#b", "h/a#SEC"),
            ("u:SEC@h/a?b?c", "u:SEC@h/a"),
            ("h/a?sig=SEC#b", "h/a?sig=SEC"),
            ("--from=h/a?sig=SEC", "h/a?sig=SEC"),
            ("status=h/a?sig=SEC", "h/a?sig=SEC"),
            ("u:SEC@h/a?b=1", "u:SEC@h/a?b"),
            ("u:SEC=@h/a", "u:SEC=@h/a"),
        ] {
            assert_eq!(
                hidden(&[word], &format!("no `{printed}` is here")),
                "no `[not shown]` is here",
                "{word:?}"
            );
        }
    }

    /// The longest value is replaced first, and a long one also where a letter
    /// adjoins it, because a miss there prints a credential.
    #[test]
    fn a_value_is_replaced_before_a_part_of_it() {
        assert_eq!(
            hidden(
                &["a?sig=SEC", "h/a?sig=SECRET"],
                "xh/a?sig=SECRETx a?sig=SEC"
            ),
            "x[not shown]x [not shown]"
        );
    }

    /// A value that is short and in ordinary text does not break a message.
    #[test]
    fn a_short_value_is_replaced_as_a_word_and_a_mark_alone_never() {
        let text = "why? (#2735) x#27 #27 is `#27` ? #";
        assert_eq!(
            hidden(&["fix", "#27", "?", "#"], text),
            "why? (#2735) x#27 [not shown] is `[not shown]` ? #"
        );
        // Seven bytes, and then eight.
        assert_eq!(hidden(&["#234567"], "#2345678"), "#2345678");
        assert_eq!(hidden(&["#2345678"], "#23456789"), "[not shown]9");
    }

    /// The path before the mark is no credential, so it stays.
    #[test]
    fn the_path_before_the_only_mark_is_named() {
        assert_eq!(
            hidden(&["h/a#SECR"], "no `h/a` holds region `SECR`"),
            "no `h/a` holds region `[not shown]`"
        );
        assert_eq!(hidden(&["x:/h*/a?SEC"], "`h*` or `x:`"), "`h*` or `x:`");
        assert_eq!(hidden(&["x:/u:SEC@h*/a"], "`h*` or `x:`"), "`h*` or `x:`");
    }

    /// A part of three bytes is an ordinary word, and one of four is hidden.
    #[test]
    fn a_part_that_is_an_ordinary_word_stays() {
        assert_eq!(
            hidden(&["f?the/this/a#x"], "the `f?the/this/a#x` this takes a x"),
            "the `[not shown]` [not shown] takes a x"
        );
    }

    /// Eight letters and digits in a row of the credential are hidden in any
    /// form, from the first one to the last one, and seven are not.
    #[test]
    fn a_piece_of_a_credential_is_hidden_in_any_form() {
        for (word, text, printed) in [
            // The slug, another case, and other marks between the letters.
            (
                "h/a?sig=Ab_9-Xy.Zq~7",
                "d/h-a-sig-ab-9-xy-zq-7.md",
                "d/h-a-[not shown].md",
            ),
            ("h/a?s=ABCDEFGH", "x-abcdefgh-x", "x-[not shown]-x"),
            ("h/a?s=abcdefgh", "x_ABCD%EFGH_x", "x_[not shown]_x"),
            // Eight, then seven, then more than the credential has.
            ("h/a#abcdefgh", "abcd-efgh", "[not shown]"),
            ("h/a#abcdefgh", "abcd-efg bcd-efgh", "abcd-efg bcd-efgh"),
            // A form that only the letters find, before one that is as typed.
            (
                "h/a#abcdefgh",
                "abcd-efgh h/a#abcdefgh",
                "[not shown] [not shown]",
            ),
            (
                "h/a#\u{e9}\u{130}cdefgh",
                "\u{e9}i\u{307}-cdefgh",
                "[not shown]",
            ),
            ("h/a#abcdefghij", "xabcd-efghijx", "x[not shown]x"),
            // Neither white space nor a line end is crossed.
            (
                "h/a#abcdefgh",
                "abcd efgh abcd\nefgh",
                "abcd efgh abcd\nefgh",
            ),
            // User information, with a password and without one.
            ("u:abcd.efgh@h/a", "u-abcd-efgh-h-a", "[not shown]-h-a"),
            ("abcd.efgh:@h/a", "abcd-efgh-h-a", "[not shown]-h-a"),
            ("abcd.efgh@h/a?b", "abcd-efgh-h-a-b", "[not shown]-h-a-b"),
            // A scheme is no part of it, and a path before one is.
            (
                "git+ssh-2.0://ab:cdefgh@h/a",
                "git+ssh-2.0 sh2.0-ab-cdefgh",
                "git+ssh-2.0 sh2.0-[not shown]",
            ),
            ("d/x://abcdef@h/a", "d-x-abcdef", "[not shown]"),
            // An `@` in a query alone is no user information.
            (
                "docs/interfaces/x?m=a@b",
                "docs/interfaces/y",
                "docs/interfaces/y",
            ),
            // A wrapped address, and a second word that has no mark.
            ("h/a?s=\nabcdefgh", "a-s-abcd-efgh", "a-[not shown]"),
            (
                "Why?no the interface-contract",
                "interface_contract",
                "interface_contract",
            ),
            // A letter that is not ASCII, which a slug drops. A cut falls on
            // the edge of a character, and one capital can give two letters.
            ("h/a#ab\u{e9}cdefg", "ab-cdefg", "ab-cdefg"),
            ("h/a#ab\u{e9}cdefgh", "ab-cdefgh", "[not shown]"),
            (
                "h/a#\u{c9}bcdefgh",
                "\u{fc}\u{e9}-BCDEFGH\u{fc}",
                "\u{fc}[not shown]\u{fc}",
            ),
            (
                "h/a#\u{130}bcdefgh",
                "\u{e9}\u{130}-bcdefgh\u{e9}",
                "\u{e9}[not shown]\u{e9}",
            ),
        ] {
            assert_eq!(hidden(&[word], text), printed, "{word:?} in {text:?}");
        }
    }

    /// The names of a refusal are not hidden for a title that holds a mark.
    #[test]
    fn a_title_with_a_mark_hides_no_word_after_white_space() {
        let text = "the shelf `decisions` declares `docs/decisions/**` for a `document`";
        for title in [
            "C# decisions",
            "Is it done? The document",
            "Fix #27 in docs/decisions/x",
            "Note: ask docs/decisions/x@y",
        ] {
            assert_eq!(hidden(&[title], text), text, "{title:?}");
        }
    }

    /// A long value and a long message are read once, so the time grows with
    /// their sum. The bound is wide, because a host under load is slow, and a
    /// search for each part of this value in turn took many times as long.
    #[test]
    fn a_long_value_and_a_long_message_take_no_long_time() {
        let many: String = (0..1000).map(|n| format!("k{n}/#v{n}*?")).collect();
        for part in [&many, "#-", "aaaa/", "a", "a:@/", "?a\\"] {
            let value = format!("h/a?{}", part.repeat((10_000 / part.len()).max(1)));
            let message = format!("no `{value}` or {value}x ");
            let long = message.repeat(1_000_000 / message.len() + 1);
            let start = std::time::Instant::now();
            let printed = hidden(&[&value], &long);
            let took = start.elapsed();
            println!("{} bytes in {} took {took:?}", value.len(), long.len());
            assert!(printed.starts_with("no `[not shown]` or [not shown]"));
            assert!(took.as_secs() < 20, "{took:?}");
        }
    }

    #[test]
    fn a_value_that_names_a_path_is_named() {
        for word in [
            "docs/x.md",
            "docs/x.md#heading",
            "r#1=2",
            "--from=r#1=2",
            "--from=./no?x",
            "./no?x",
            "no/such",
        ] {
            assert_eq!(hidden(&[word], word), word);
        }
        // The text before the `#` holds another mark, or nothing is there.
        for word in [
            "docs/x.md?s#a",
            "r?1#a",
            "docs/x#heading",
            "#heading",
            "?=docs/x.md",
        ] {
            assert_eq!(hidden(&[word], word), "[not shown]", "{word:?}");
        }
    }
}
