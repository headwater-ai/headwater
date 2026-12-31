// SPDX-License-Identifier: Apache-2.0
//! The four words of `headwater json`. Each one reads standard input to its
//! end and returns the artifact, or the sentence that refuses.
//!
//! The library prints nothing. `main` writes both through the one writer that
//! never panics on a full stream, and a refusal exits 1.

use crate::refusals::json_reached_nothing;
use headwater_yaml::json;

/// Standard input, whole, or `None` where it is not text.
///
/// Each word reads one message, so this reads to the end rather than by line.
/// A harness writes one object and closes the stream.
fn stdin_text() -> Option<String> {
    use std::io::Read;
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text).ok()?;
    Some(text)
}

/// The object on standard input, or the refusal of bytes that are not text.
fn object() -> Result<String, String> {
    stdin_text()
        .ok_or_else(|| "standard input is not text, so no JSON object was read from it".to_string())
}

/// `headwater json field <key>...`.
///
/// The artifact is the member with a newline after it. A shell substitution
/// strips that newline, and a person reading the value at a terminal gets a
/// line rather than a value with the prompt against it.
///
/// The refusal names the path, or the escape that is half of a surrogate pair.
/// Every way of reaching no scalar has one exit status, for the reason that
/// [`json::field`] states: a caller that told them apart would act on the
/// shape of a message it did not write.
pub fn field(path: &[String]) -> Result<String, String> {
    let text = object()?;
    json::field(&text, path)
        .map(|value| format!("{value}\n"))
        .ok_or_else(|| json_reached_nothing(&text, path, "no scalar"))
}

/// `headwater json count [<key>...]`.
///
/// With no key it counts the object on standard input itself, which is the
/// reading a caller wants when the message is the collection.
pub fn count(path: &[String]) -> Result<String, String> {
    let text = object()?;
    json::count(&text, path)
        .map(|count| format!("{count}\n"))
        .ok_or_else(|| json_reached_nothing(&text, path, "no array and no object"))
}

/// `headwater json list [<key>...]`.
///
/// The artifact is one line for each scalar, and it is empty where the
/// collection holds none. A path that reaches no collection is refused with
/// the sentence of [`count`], because the two reach the same members.
pub fn list(path: &[String]) -> Result<String, String> {
    let text = object()?;
    json::list(&text, path)
        .ok_or_else(|| json_reached_nothing(&text, path, "no array and no object"))
}

/// `headwater json quote`.
///
/// The artifact is one JSON string literal and nothing else, so a caller can
/// put it straight into the object it writes back to a harness. No newline
/// follows it, because a literal is a fragment of a message rather than a
/// message.
pub fn quote() -> Result<String, String> {
    match stdin_text() {
        Some(text) => Ok(json::Json::string(text).render()),
        None => Err("standard input is not text, so nothing was quoted".to_string()),
    }
}
