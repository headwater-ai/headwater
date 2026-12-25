// SPDX-License-Identifier: Apache-2.0
//! The arguments that a verb refuses and does not print, because each can be a
//! signed address (#2701, #2719, #2735).
//!
//! Two rules about a path are here. [`other_scheme`] is about `taxonomy vendor` alone, and
//! it reads the text of the argument. [`not_shown`] is about each verb that
//! reads a path where a person can paste an address, which are `taxonomy
//! vendor`, `taxonomy diff`, `taxonomy migrate`, `taxonomy publish`,
//! `releases --index` and, for `--root`, each verb but the few that answer
//! without one. It also reads the disk, because the disk is what tells a real path from an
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

use std::path::Path;

use clap::error::{ContextKind, ContextValue};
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
    let explicit = ["./", "../", ".\\", "..\\", "\\"]
        .iter()
        .any(|form| argument.starts_with(form))
        || (argument.starts_with('/') && !argument.starts_with("//"));
    if explicit {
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

/// The refusal of `--root` or of a flag of `taxonomy publish` that can be a
/// signed address, decided before the verb reads or removes anything.
///
/// A verb that answers without a root does not refuse one, and none of them
/// prints it. `hook` is the reason that this is a list: a hook that fails stops
/// a session. `derived` reads the root, and over an absent one it reports no
/// artifact and exits 0. A new verb is not on the list, so its root is guarded
/// until somebody puts it here.
#[must_use]
pub fn before_the_verb(root: &Path, verb: &Verb) -> Option<String> {
    let answers_without_a_root = matches!(
        verb,
        Verb::Hook { .. }
            | Verb::Help { .. }
            | Verb::Completions { .. }
            | Verb::Releases(_)
            | Verb::Json { .. }
            | Verb::Derived {}
            | Verb::MergeDriver { .. }
            | Verb::Other(_)
    );
    if !answers_without_a_root {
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
        can_be_signed, first_word, not_shown, other_scheme, refusal, refused_by_the_parser, shown,
        without_the_recipe,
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
}
