// SPDX-License-Identifier: Apache-2.0
//! The credential that the environment gives a fetch, and the form of an
//! address that a message can print.
//!
//! [HW-DR-0184](../../../../docs/decisions/0184-the-vendor-credential-and-the-origin-that-may-receive-it-both-come-from-the-environment-and-only-the-first-request-carries-it.md)
//! rules both. The origin that may receive the value comes from the
//! environment too, because a pull request edits the declaration that names
//! the location, and a digest is checked only after the request is sent.
//! This crate reads no variable itself: the caller hands over the two values.

use std::ffi::{OsStr, OsString};
use std::fmt;

use ureq::http::{HeaderValue, Uri};

use crate::{loopback, Error};

/// The variable that holds the whole value of the `Authorization` header.
pub const AUTHORIZATION: &str = "HEADWATER_VENDOR_AUTHORIZATION";

/// The variable that names the one origin that may receive it.
pub const ORIGIN: &str = "HEADWATER_VENDOR_ORIGIN";

/// What takes the place of text that can hold a password.
const HIDDEN: &str = "[not shown]";

/// The scheme, host and port of a request: what a credential is bound to.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Origin {
    scheme: &'static str,
    /// In lower case, with the brackets of an IPv6 address.
    host: String,
    port: u16,
}

impl Origin {
    /// The origin of a parsed address, or `None` where it has no `http` or
    /// `https` scheme, no host, or a port that is not a number.
    ///
    /// It takes the [`Uri`] that the client connects with and never a string,
    /// so that the comparison and the connection cannot read one address in
    /// two ways. The client reads a port that is not a number as the default
    /// port of the scheme, so such an address has no origin here.
    pub(crate) fn of(address: &Uri) -> Option<Self> {
        let (scheme, default) = match address.scheme_str()? {
            scheme if scheme.eq_ignore_ascii_case("https") => ("https", 443),
            scheme if scheme.eq_ignore_ascii_case("http") => ("http", 80),
            _ => return None,
        };
        let authority = address.authority()?;
        let host = authority.host();
        let place = authority.as_str();
        let place = place.rsplit_once('@').map_or(place, |(_, place)| place);
        let port = match place.strip_prefix(host)? {
            "" | ":" => default,
            port => {
                let digits = port.strip_prefix(':')?;
                if !digits.bytes().all(|byte| byte.is_ascii_digit()) {
                    return None;
                }
                digits.parse().ok()?
            }
        };
        (!host.is_empty()).then(|| Self {
            scheme,
            host: host.to_ascii_lowercase(),
            port,
        })
    }

    /// The origin that `written` names and nothing else, or `None`.
    fn alone(written: &str) -> Option<Self> {
        let (_, place) = written.split_once("://")?;
        if place.contains(['/', '?', '#', '@']) {
            return None;
        }
        let origin = Self::of(&written.parse().ok()?)?;
        let bare = origin.host.trim_start_matches('[').trim_end_matches(']');
        (origin.scheme == "https" || loopback(bare)).then_some(origin)
    }
}

impl fmt::Display for Origin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}://{}", self.scheme, self.host)?;
        match (self.scheme, self.port) {
            ("https", 443) | ("http", 80) => Ok(()),
            (_, port) => write!(f, ":{port}"),
        }
    }
}

/// A credential and the one origin that may receive it.
///
/// It has no `Display`, and its `Debug` prints a fixed word, so that no
/// message, assertion or panic can carry the value.
pub struct Credential {
    value: HeaderValue,
    origin: Origin,
}

impl fmt::Debug for Credential {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Credential(not shown)")
    }
}

impl Credential {
    /// Read the credential from the values of [`AUTHORIZATION`] and
    /// [`ORIGIN`]. An empty value counts as not set, because CI gives an
    /// absent secret as an empty string. `None` where there is no credential.
    ///
    /// # Errors
    ///
    /// [`Error::Credential`] where the credential is there and the origin is
    /// not, and where either is not a value this crate can use. The message
    /// names the variable and never repeats a value, because the two are easy
    /// to swap.
    pub fn read(
        authorization: Option<OsString>,
        origin: Option<OsString>,
    ) -> Result<Option<Self>, Error> {
        let set = |value: Option<OsString>| value.filter(|value| !value.is_empty());
        let origin = set(origin)
            .map(|written| {
                written.to_str().and_then(Origin::alone).ok_or_else(|| {
                    Error::Credential(format!(
                        "`{ORIGIN}` is not one origin. Write `https://<host>` or \
                             `https://<host>:<port>`, with no path, no final `/`, no query and no \
                             user name. An `http://` origin is accepted for this machine only"
                    ))
                })
            })
            .transpose()?;
        let Some(authorization) = set(authorization) else {
            return Ok(None);
        };
        let value = header(&authorization).ok_or_else(|| {
            Error::Credential(format!(
                "`{AUTHORIZATION}` holds a character that a header cannot carry, such as a line \
                 feed at its end. Set it to the value of the `Authorization` header alone"
            ))
        })?;
        let Some(origin) = origin else {
            return Err(Error::Credential(format!(
                "`{AUTHORIZATION}` is set and `{ORIGIN}` is not, so nothing says which server may \
                 receive the credential. Set `{ORIGIN}` to that server, such as \
                 `https://artifacts.example.com`"
            )));
        };
        Ok(Some(Self { value, origin }))
    }

    /// The header value, where `origin` is the one that may receive it.
    pub(crate) fn value_for(&self, origin: &Origin) -> Option<HeaderValue> {
        (self.origin == *origin).then(|| self.value.clone())
    }

    /// The line that says a fetch of `location` goes on without this
    /// credential, or `None` where the location is at the bound origin. An
    /// address that does not read gives `None` too, because [`crate::fetch`]
    /// refuses it.
    #[must_use]
    pub fn withheld(&self, location: &str) -> Option<String> {
        let origin = Origin::of(&location.parse().ok()?)?;
        if origin == self.origin {
            return None;
        }
        // An `@` after the host can be the end of a password that holds a
        // `/`, and the host and port are then a part of it.
        let named = if past_the_host(location).contains('@') {
            shown(location)
        } else {
            origin.to_string()
        };
        Some(format!(
            "the credential was not sent. `{ORIGIN}` names {}, and the location is at {named}",
            self.origin
        ))
    }
}

/// `written` as a header value. A header carries the printable characters of
/// ASCII, and this crate holds that itself rather than leave it to the client.
fn header(written: &OsStr) -> Option<HeaderValue> {
    let written = written.to_str()?;
    if !written.bytes().all(|byte| (b' '..=b'~').contains(&byte)) {
        return None;
    }
    let mut value = HeaderValue::from_str(written).ok()?;
    value.set_sensitive(true);
    Some(value)
}

/// What follows the host and port of an address.
fn past_the_host(location: &str) -> &str {
    let rest = location
        .split_once("://")
        .map_or(location, |(_, rest)| rest);
    &rest[rest.find(['/', '?', '#']).unwrap_or(rest.len())..]
}

/// `location` as a message prints it: with no user information, no query and
/// no fragment, because a signed address is a credential.
///
/// A password that holds a `/`, a `?` or a `#` ends the host early, and the
/// address then reads as another host with an `@` in its path. Nothing tells
/// that from a path that holds an `@`, so no text before the last `@` is
/// printed. Where that `@` is in a query or a fragment, the text after it can
/// be a part of a signature, and it is not printed either.
///
/// A control character, a line separator, a paragraph separator or a
/// bidirectional formatting character in what is left is printed as its
/// escape, `\u{202e}` for a right-to-left override, because a terminal or a
/// log viewer obeys the raw character: an escape sequence moves the cursor, a
/// line feed or a separator starts a line that the message did not write, and
/// an override reorders the text a reader sees.
#[must_use]
pub fn shown(location: &str) -> String {
    let mut printed = String::new();
    for character in public(location).chars() {
        if moves_the_line(character) {
            printed.extend(character.escape_unicode());
        } else {
            printed.push(character);
        }
    }
    printed
}

/// Whether a terminal obeys `character` and does not print it: a C0 or C1
/// control, the line separator or the paragraph separator, or one of the
/// twelve bidirectional formatting characters (the Arabic letter mark, the
/// two directional marks, the five embeddings and overrides with their pop,
/// and the four isolates with theirs). The two separators are in neither of
/// the other groups, and a viewer that honors one starts a line.
fn moves_the_line(character: char) -> bool {
    character.is_control()
        || matches!(
            character,
            '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}'
        )
}

/// The part of `location` that holds no credential, as it was written.
fn public(location: &str) -> String {
    let (scheme, rest) = location.split_once("://").unwrap_or(("", location));
    let host_end = rest.len() - past_the_host(location).len();
    let public_end = rest.find(['?', '#']).unwrap_or(rest.len());
    let text = match rest.rfind('@') {
        None => rest[..public_end].to_string(),
        Some(at) if at < host_end => rest[at + 1..public_end].to_string(),
        Some(at) if at < public_end => format!("{HIDDEN}{}", &rest[at..public_end]),
        Some(_) => HIDDEN.to_string(),
    };
    format!("{scheme}://{text}")
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALUE: &str = "Bearer made-up-value";

    fn credential(origin: &str) -> Credential {
        Credential::read(Some(VALUE.into()), Some(origin.into()))
            .expect("the origin reads")
            .expect("a credential is there")
    }

    fn receives(bound: &str, location: &str) -> bool {
        let origin = Origin::of(&location.parse().expect("the address parses"))
            .expect("the address has an origin");
        let receives = credential(bound).value_for(&origin).is_some();
        assert_eq!(
            credential(bound).withheld(location).is_none(),
            receives,
            "{bound} {location}: the line and the header disagree"
        );
        receives
    }

    #[test]
    fn only_an_equal_scheme_host_and_port_receives_the_credential() {
        for (bound, location) in [
            ("https://good.example", "https://good.example/x.zip"),
            ("https://good.example", "https://good.example:443/x.zip"),
            ("https://good.example:443", "https://good.example/x.zip"),
            ("https://Good.Example", "HTTPS://GOOD.example/x.zip"),
            ("https://good.example:8443", "https://good.example:8443"),
            ("https://good.example", "https://u:p@good.example/x.zip"),
            ("http://[::1]:81", "http://[::1]:81/x.zip"),
            ("http://localhost:80", "http://localhost/x.zip"),
        ] {
            assert!(receives(bound, location), "{bound} {location}");
        }
        for (bound, location) in [
            (
                "https://good.example",
                "https://good.example.attacker.test/",
            ),
            ("https://good.example", "https://attacker.test/good.example"),
            ("https://good.example", "https://sub.good.example/"),
            ("https://good.example", "https://good.example./"),
            (
                "https://good.example",
                "https://good.example@attacker.test/",
            ),
            (
                "https://good.example",
                "https://attacker.test?@good.example/",
            ),
            (
                "https://good.example",
                "https://attacker.test/@good.example/",
            ),
            ("https://good.example", "https://good.example:8443/"),
            ("https://good.example:8443", "https://good.example/"),
            ("https://good.example:80", "http://good.example/"),
            ("https://good.example", "http://good.example/"),
            ("https://good.example", "http://good.example:443/"),
            ("https://localhost:81", "http://localhost:81/"),
            ("http://localhost:81", "https://localhost:81/"),
            ("http://localhost:81", "http://127.0.0.1:81/"),
        ] {
            assert!(!receives(bound, location), "{bound} {location}");
        }
    }

    /// The client reads such a port as the default one, so an address with it
    /// would reach a port that the text does not name.
    #[test]
    fn an_address_whose_port_is_not_a_number_has_no_origin() {
        for address in ["https://h:99999/x", "https://h:abc/x", "https://h:+443/x"] {
            let origin = address.parse().ok().and_then(|uri| Origin::of(&uri));
            assert!(origin.is_none(), "{address}");
            assert!(Origin::alone(address.trim_end_matches("/x")).is_none());
        }
    }

    #[test]
    fn a_value_is_read_whole_or_refused_by_the_name_of_its_variable() {
        let read = |authorization: &str, origin: &str| {
            Credential::read(Some(authorization.into()), Some(origin.into()))
        };
        assert!(read("", "https://h.example").unwrap().is_none());
        assert!(read("", "").unwrap().is_none());
        assert!(Credential::read(None, None).unwrap().is_none());
        assert_eq!(credential("https://h.example").value, VALUE);
        // Not trimmed.
        let spaced = read(" a ", "https://h.example").unwrap().unwrap();
        assert_eq!(spaced.value, " a ");

        for value in ["a\n", "a\r\nHost: b", "a\0", "a\tb", "a\u{7f}", "\u{e9}"] {
            let error = read(value, "https://h.example").unwrap_err().to_string();
            assert!(error.contains(AUTHORIZATION), "{value:?}: {error}");
        }
        for origin in [
            "https://h.example/",
            "https://h.example/x",
            "https://h.example?x",
            "https://h.example#x",
            "https://u@h.example",
            "https://h.example\n",
            "https://",
            "https://:443",
            "http://h.example",
            "http://127.0.0.1.h.example",
            "ftp://h.example",
            "h.example",
            VALUE,
        ] {
            for value in [VALUE, ""] {
                let error = read(value, origin).unwrap_err().to_string();
                assert!(error.contains(ORIGIN), "{origin:?}: {error}");
                assert!(!error.contains("made-up"), "{origin:?}: {error}");
            }
        }
        let error = read(VALUE, "").unwrap_err().to_string();
        assert!(
            error.contains(AUTHORIZATION) && error.contains(ORIGIN),
            "{error}"
        );
    }

    #[test]
    fn the_debug_form_of_a_credential_holds_no_value() {
        let credential = credential("https://h.example");
        assert_eq!(format!("{credential:?}"), "Credential(not shown)");
        assert_eq!(format!("{:?}", credential.value), "Sensitive");
    }

    #[test]
    fn a_shown_address_holds_no_password_query_or_fragment() {
        for (written, printed) in [
            ("https://h.example/a/x.zip", "https://h.example/a/x.zip"),
            ("https://h.example:81", "https://h.example:81"),
            ("https://u:SEC@h.example/x", "https://h.example/x"),
            ("https://u:S@EC@h.example/x", "https://h.example/x"),
            ("https://h.example/x?sig=SEC", "https://h.example/x"),
            ("https://h.example/x#SEC", "https://h.example/x"),
            ("https://h.example?SEC", "https://h.example"),
            ("https://u:SEC/RET@h/x", "https://[not shown]@h/x"),
            ("https://u:1/SEC@h/x?SEC", "https://[not shown]@h/x"),
            ("https://u:SEC#RET@h/x", "https://[not shown]"),
            ("https://u:SEC?RET@h/x", "https://[not shown]"),
            ("https://h/x?sig=SEC@RET", "https://[not shown]"),
            ("https://u:SEC@h/x?sig=S@RET", "https://[not shown]"),
            ("https://h/a\u{202e}b.zip", "https://h/a\\u{202e}b.zip"),
            (
                "https://h/a\u{1b}[31mb\nc",
                "https://h/a\\u{1b}[31mb\\u{a}c",
            ),
            (
                "https://h\u{2066}.example/x",
                "https://h\\u{2066}.example/x",
            ),
            ("ht\u{200f}tp://h/x", "ht\\u{200f}tp://h/x"),
            ("https://h/a\u{2028}b?sig=SEC", "https://h/a\\u{2028}b"),
            (
                "https://h\u{2029}.example/x",
                "https://h\\u{2029}.example/x",
            ),
            ("https://h/\u{85}\u{7f}\0", "https://h/\\u{85}\\u{7f}\\u{0}"),
            ("https://h/caf\u{e9}/\u{5d0}", "https://h/caf\u{e9}/\u{5d0}"),
        ] {
            assert_eq!(shown(written), printed, "{written}");
        }
    }

    /// Each character that moves the text of a line, or the cursor, is one
    /// that a message prints as an escape, and no other character is. The
    /// line separator and the paragraph separator are neither a control nor a
    /// bidirectional mark, and a viewer that honors them starts a line.
    #[test]
    fn a_shown_address_escapes_each_control_each_bidirectional_mark_and_each_separator() {
        let marks = [
            '\u{61c}', '\u{200e}', '\u{200f}', '\u{2028}', '\u{2029}', '\u{202a}', '\u{202b}',
            '\u{202c}', '\u{202d}', '\u{202e}', '\u{2066}', '\u{2067}', '\u{2068}', '\u{2069}',
        ];
        let controls = ('\0'..='\u{9f}').filter(|c| c.is_control());
        let mut escaped = 0;
        for mark in controls.chain(marks) {
            let printed = shown(&format!("https://h/a{mark}b"));
            assert_eq!(
                printed,
                format!("https://h/a\\u{{{:x}}}b", u32::from(mark)),
                "U+{:04X}",
                u32::from(mark)
            );
            escaped += 1;
        }
        assert_eq!(escaped, 65 + 14);
        for kept in [
            ' ', '~', '\u{a0}', '\u{61b}', '\u{61d}', '\u{200d}', '\u{2010}', '\u{2027}',
            '\u{202f}', '\u{2065}', '\u{206a}',
        ] {
            let written = format!("https://h/a{kept}b");
            assert_eq!(shown(&written), written, "U+{:04X}", u32::from(kept));
        }
    }

    /// The host and port of such an address can be a part of a password.
    #[test]
    fn the_line_for_a_withheld_credential_names_no_part_of_a_password() {
        let line = credential("https://good.example")
            .withheld("https://user:123/45@h.example/x.zip")
            .unwrap();
        assert!(!line.contains("123") && !line.contains("user:"), "{line}");
        assert!(line.contains("https://[not shown]@h.example/x.zip"));
        let line = credential("https://good.example")
            .withheld("https://user:SEC@h.example:81/x.zip?SEC")
            .unwrap();
        assert!(line.contains("https://good.example,"), "{line}");
        assert!(line.ends_with("https://h.example:81"), "{line}");
    }
}
