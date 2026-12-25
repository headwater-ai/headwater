// SPDX-License-Identifier: Apache-2.0
//! The argument of `taxonomy vendor` that is an address this verb does not
//! take (#2701).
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

/// The refusal of an argument that [`other_scheme`] names, or `None` for an
/// argument that `vendor` reads.
///
/// The line prints the scheme alone, and only one that holds nothing but
/// ASCII letters, digits, `+`, `-` and `.`. So no part of the argument that
/// can be a credential, or that can move the line on a terminal, reaches a
/// stream.
#[must_use]
pub fn refusal(argument: &str) -> Option<String> {
    let scheme = other_scheme(argument)?;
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

#[cfg(test)]
mod tests {
    use super::{other_scheme, refusal};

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
