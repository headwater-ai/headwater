// SPDX-License-Identifier: Apache-2.0
//! The arguments that a verb refuses and does not print, because each can be a
//! signed address (#2701, #2719).
//!
//! Two rules are here. [`other_scheme`] is about `taxonomy vendor` alone, and
//! it reads the text of the argument. [`not_shown`] is about each verb that
//! reads a path where a person can paste an address, which are `taxonomy
//! vendor`, `taxonomy diff`, `taxonomy migrate` and `releases --index`. It
//! also reads the disk, because the disk is what tells a real path from an
//! address with a mistyped scheme: a real path has something at it.
//!
//! `vendor` takes a directory or an `https://` location. An argument with
//! another scheme, such as `ftp://h/a?sig=...`, was read as a path, and a
//! message about a path prints the path whole. The query of a signed address
//! is a credential, so such an argument is refused before any path is read,
//! and the refusal prints the scheme alone.
//!
//! This module is in the library and not in `main.rs`, and it calls nothing
//! in `headwater-fetch`, so the build without the `fetch` feature refuses the
//! same arguments with the same line.

use std::path::Path;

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
/// query, a fragment, or user information with a password or after a scheme.
///
/// An argument that opens with an explicit path form cannot: `./`, `../`,
/// `.\`, `..\`, `\`, or one `/` that no second `/` follows. A person who types
/// one of these means a path.
///
/// User information is a `:` before the last `@`, so `dist/@acme/pkg@1.2` has
/// none. The `:` of a drive, as in `C:\x@1`, does not count. A drive is one
/// ASCII letter, `:` and then a separator, so `u:PW@h/a` has a password.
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
    argument.contains(['?', '#'])
        || after_drive
            .rsplit_once('@')
            .is_some_and(|(before, _)| before.contains(':'))
}

#[cfg(test)]
mod tests {
    use super::{can_be_signed, not_shown, other_scheme, refusal};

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
}
