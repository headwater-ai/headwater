// SPDX-License-Identifier: Apache-2.0
//! Just enough JSON to speak a protocol, written out rather than depended on.
//!
//! The engine carries two third-party crates, and both are parsers for formats
//! it did not invent. A serializer for a format this narrow is a smaller thing
//! than the dependency would be: the writer below emits strings, numbers,
//! arrays and objects, and the reader is [`crate::load`], because JSON is a
//! subset of the YAML 1.2 core schema that the loader already implements.
//!
//! The writer sits beside that reader for one reason. Three crates emit JSON —
//! a protocol message, a generated descriptor and a capture-cost reading — and
//! a writer that lived in any one of them would be a dependency the other two
//! take on a crate they need for nothing else.
//!
//! # What that reader does and does not accept
//!
//! It accepts what a protocol message is made of: flow mappings, flow
//! sequences, double-quoted strings, and plain scalars for numbers. It refuses
//! a duplicate key, which JSON permits and no protocol message needs, and it
//! carries no `null` or boolean type of its own
//! ([Q2](../../../../docs/spec/decisions.md#q2--schema-format)), so a caller
//! reads those through [`crate::core_schema`]. Both limits are stated
//! here because, with the surrogate rule below, they are the whole of the
//! difference from a JSON library.
//!
//! One escape is read here and not by the loader. JSON writes a character
//! outside the basic plane as two `\u` escapes, a surrogate pair, and YAML's
//! `\u` names a code point, so the loader refuses each half. [`field`],
//! [`count`] and [`list`] join the pair into its character before the load,
//! and they give nothing for a document that holds half of a pair, because that half stands
//! for no character. [`unpaired_surrogate`] names it.

/// A JSON value this crate writes.
///
/// Deliberately small. Every message this crate emits is built from these four
/// shapes, and a value the protocol does not need is a value nothing tests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Json {
    /// Written as it stands, which is how a request identifier is echoed back
    /// in the type it arrived in.
    Raw(String),
    String(String),
    Bool(bool),
    Array(Vec<Json>),
    /// In insertion order, because a recorded response is read by a person and
    /// a map that reordered itself would be a diff on every run.
    Object(Vec<(String, Json)>),
}

impl Json {
    pub fn string(text: impl Into<String>) -> Json {
        Json::String(text.into())
    }

    pub fn object(members: impl IntoIterator<Item = (&'static str, Json)>) -> Json {
        Json::Object(
            members
                .into_iter()
                .map(|(key, value)| (key.to_string(), value))
                .collect(),
        )
    }

    pub fn render(&self) -> String {
        let mut out = String::new();
        self.write(&mut out);
        out
    }

    /// The same value, indented, and ending in a newline.
    ///
    /// A protocol message is one line, because the client that reads it is a
    /// program and a newline inside a framed message buys nothing. A generated
    /// file is committed and read in a diff, so a change to one member has to
    /// arrive as a change to one line. Two renderings, one value, and the
    /// escaping below is shared rather than copied.
    ///
    /// An empty array or object stays on its own line. A two-line form for
    /// nothing is noise, and it is also a member that a diff would show moving
    /// when the thing it holds is still empty.
    pub fn render_pretty(&self) -> String {
        let mut out = String::new();
        self.write_pretty(0, &mut out);
        out.push('\n');
        out
    }

    fn write_pretty(&self, depth: usize, out: &mut String) {
        match self {
            Json::Array(items) if !items.is_empty() => {
                out.push_str("[\n");
                for (at, item) in items.iter().enumerate() {
                    indent(depth + 1, out);
                    item.write_pretty(depth + 1, out);
                    out.push_str(match at + 1 < items.len() {
                        true => ",\n",
                        false => "\n",
                    });
                }
                indent(depth, out);
                out.push(']');
            }
            Json::Object(members) if !members.is_empty() => {
                out.push_str("{\n");
                for (at, (key, value)) in members.iter().enumerate() {
                    indent(depth + 1, out);
                    escape(key, out);
                    out.push_str(": ");
                    value.write_pretty(depth + 1, out);
                    out.push_str(match at + 1 < members.len() {
                        true => ",\n",
                        false => "\n",
                    });
                }
                indent(depth, out);
                out.push('}');
            }
            other => other.write(out),
        }
    }

    fn write(&self, out: &mut String) {
        match self {
            Json::Raw(text) => out.push_str(text),
            Json::Bool(value) => out.push_str(match value {
                true => "true",
                false => "false",
            }),
            Json::String(text) => escape(text, out),
            Json::Array(items) => {
                out.push('[');
                for (at, item) in items.iter().enumerate() {
                    if at > 0 {
                        out.push(',');
                    }
                    item.write(out);
                }
                out.push(']');
            }
            Json::Object(members) => {
                out.push('{');
                for (at, (key, value)) in members.iter().enumerate() {
                    if at > 0 {
                        out.push(',');
                    }
                    escape(key, out);
                    out.push(':');
                    value.write(out);
                }
                out.push('}');
            }
        }
    }
}

fn indent(depth: usize, out: &mut String) {
    for _ in 0..depth {
        out.push_str("  ");
    }
}

/// A JSON string literal.
///
/// Every control character below `0x20` is escaped, because a summary is prose
/// an author wrote and a tab in it would otherwise produce a message no client
/// can parse. The two-character forms are used where JSON has one, and `\u00XX`
/// otherwise.
///
/// DEL and the C1 range are escaped as well, which JSON permits and a parser
/// reads back to the same character. A raw one reaches a terminal that shows
/// the document, and U+009B opens a control sequence on some terminals (#1970).
/// So are the line separator, the paragraph separator and the twelve
/// bidirectional formatting characters, which break or reorder the line that a
/// terminal shows (#2442). It is the set of `headwater_paint::visible`, and a
/// unit test in `engine/crates/cli/src/releases.rs` holds the two equal.
///
/// U+FFFE and U+FFFF are escaped because YAML permits neither one raw
/// (`c-printable`), so the loader of this crate refuses a document that holds
/// one. `headwater init --harness` reads back with that loader the settings
/// file it wrote with this function (#2758).
fn escape(text: &str, out: &mut String) {
    use std::fmt::Write;
    out.push('"');
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            escaped
                if escaped.is_control()
                    || matches!(
                        escaped,
                        '\u{61c}'
                            | '\u{200e}'
                            | '\u{200f}'
                            | '\u{2028}'..='\u{202e}'
                            | '\u{2066}'..='\u{2069}'
                            | '\u{fffe}'
                            | '\u{ffff}'
                    ) =>
            {
                let _ = write!(out, "\\u{:04x}", escaped as u32);
            }
            other => out.push(other),
        }
    }
    out.push('"');
}

/// One member of a JSON document, addressed by a path of steps.
///
/// `field(payload, ["tool_input", "file_path"])` reads `.tool_input.file_path`,
/// and `field(payload, ["related", "0", "target"])` reads `.related[0].target`:
/// a step into an array is a decimal index.
/// The answer is the text of a scalar: a string as it stands with its escapes
/// resolved, a number as it was written, and `true` or `false` for a boolean,
/// which is what a caller reading a flag off a wire compares against.
///
/// `None` is every way the read does not reach a scalar, and a caller that
/// distinguished them would be a caller acting on the shape of a message it
/// did not write. The document will not parse, a step of the path is one the
/// member cannot take (a key into an array, an index past its end, or any
/// step into a scalar), a key is absent, the member is an array or an object,
/// or it resolves to null. A hook treats all six as "the harness said nothing", and
/// the [hook contract](../../../../docs/spec/ai-integration.md#the-hook-contract-and-what-a-hook-cannot-bind)
/// makes that silence an outcome rather than a failure.
pub fn field(document: &str, path: &[String]) -> Option<String> {
    let scalar = walk(document, path)?.value.as_scalar()?.clone();
    match crate::core_schema::as_null(&scalar) {
        true => None,
        false => Some(scalar.text),
    }
}

/// How many elements the array or the mapping at that path holds.
///
/// A caller reads this to tell an empty collection from one with something in
/// it, which is a question `field` cannot answer and a caller cannot ask by
/// indexing: an empty array and an absent member both give nothing back, and
/// they are different facts about the message. `None` where the path reaches
/// no collection, on the same six grounds as [`field`].
pub fn count(document: &str, path: &[String]) -> Option<usize> {
    let node = walk(document, path)?;
    match &node.value {
        crate::value::Value::Seq(items) => Some(items.len()),
        crate::value::Value::Map(members) => Some(members.len()),
        crate::value::Value::Scalar(_) => None,
    }
}

/// Every scalar below the member at that path, one line for each, in document
/// order: each step from that member to the scalar, then the value, with a tab
/// between two parts.
///
/// A caller that needs many values of one document reads them all with this,
/// where one [`field`] for each value parses the document once for each value
/// (#2602). A step and a value write `\`, a tab, a newline and a carriage
/// return as `\\`, `\t`, `\n` and `\r`, so a line of the answer is always one
/// scalar. A null gives no line, because [`field`] gives nothing for one.
///
/// `None` where the path reaches no collection, as [`count`] gives it. The
/// text is empty where the collection holds no scalar, which is another fact.
pub fn list(document: &str, path: &[String]) -> Option<String> {
    let node = walk(document, path)?;
    if node.value.as_scalar().is_some() {
        return None;
    }
    let mut lines = String::new();
    below(&node.value, "", &mut lines);
    Some(lines)
}

/// The lines of [`list`] for one value, each of which opens with `steps`.
fn below(value: &crate::value::Value, steps: &str, lines: &mut String) {
    match value {
        crate::value::Value::Seq(items) => {
            for (at, item) in items.iter().enumerate() {
                below(&item.value, &format!("{steps}{at}\t"), lines);
            }
        }
        crate::value::Value::Map(members) => {
            for member in members {
                let step = one_line(&member.key.value);
                below(&member.value.value, &format!("{steps}{step}\t"), lines);
            }
        }
        crate::value::Value::Scalar(scalar) if crate::core_schema::as_null(scalar) => {}
        crate::value::Value::Scalar(scalar) => {
            lines.push_str(steps);
            lines.push_str(&one_line(&scalar.text));
            lines.push('\n');
        }
    }
}

/// The text with the four characters that a line of [`list`] needs for itself
/// written as escapes.
fn one_line(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('\t', "\\t")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

/// The first `\u` escape of a JSON document that is half of a surrogate pair
/// with no other half, as it is written, or `None` where every one is paired.
///
/// [`field`], [`count`] and [`list`] return `None` for such a document, as for
/// any document that does not parse. This is the reason, for a caller that
/// prints one: the escape stands for no character, so no reading of the
/// document is a right one.
pub fn unpaired_surrogate(document: &str) -> Option<String> {
    join_pairs(document).err()
}

/// The 16-bit unit of the `\u` escape that opens at `at`, or `None` where the
/// bytes there are not `\u` and four hexadecimal digits.
fn unit(bytes: &[u8], at: usize) -> Option<u32> {
    let escape = bytes.get(at..at + 6)?;
    if &escape[..2] != b"\\u" || !escape[2..].iter().all(u8::is_ascii_hexdigit) {
        return None;
    }
    u32::from_str_radix(std::str::from_utf8(&escape[2..]).ok()?, 16).ok()
}

/// The document with each escaped surrogate pair replaced by its character,
/// or the first unpaired surrogate escape as it is written.
///
/// JSON writes a character outside the basic plane as two `\u` escapes, a
/// high surrogate and then a low one. YAML's `\u` names a code point, so the
/// loader refuses each half, and the whole document with it (#2651). The
/// character itself is one that the loader reads inside a double-quoted
/// string, so the pair is joined here, before the load.
///
/// Three limits keep this from being a second reader. It reads an escape only
/// inside a double-quoted string, where an escaped backslash is skipped as a
/// pair of bytes, so `\\ud83d` is a backslash and six characters. It touches
/// no escape that is not a surrogate: a `\u` escape inside the basic plane,
/// and one whose digits are wrong, reach the loader as they were written. And
/// a document with no `\u` in it is handed back as it is, unread.
fn join_pairs(document: &str) -> Result<std::borrow::Cow<'_, str>, String> {
    if !document.contains("\\u") {
        return Ok(std::borrow::Cow::Borrowed(document));
    }
    let bytes = document.as_bytes();
    let mut out = String::with_capacity(document.len());
    let mut copied = 0;
    let mut at = 0;
    let mut quoted = false;
    while at < bytes.len() {
        match bytes[at] {
            b'"' => {
                quoted = !quoted;
                at += 1;
            }
            b'\\' if quoted => {
                let Some(first) = unit(bytes, at) else {
                    // Any other escape is two bytes, and the second is not
                    // read again, so `\\` and `\"` open nothing.
                    at += 2;
                    continue;
                };
                let written = || document[at..at + 6].to_string();
                match first {
                    0xD800..=0xDBFF => {
                        let second = unit(bytes, at + 6)
                            .filter(|second| (0xDC00..=0xDFFF).contains(second))
                            .ok_or_else(written)?;
                        let scalar = 0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00);
                        out.push_str(&document[copied..at]);
                        out.push(char::from_u32(scalar).ok_or_else(written)?);
                        at += 12;
                        copied = at;
                    }
                    0xDC00..=0xDFFF => return Err(written()),
                    _ => at += 6,
                }
            }
            _ => at += 1,
        }
    }
    out.push_str(&document[copied..]);
    Ok(std::borrow::Cow::Owned(out))
}

/// A step into an array: decimal digits only, so `+0`, `-1` and `0x1` are
/// steps the array cannot take rather than spellings of an index.
fn index(step: &str) -> Option<usize> {
    match !step.is_empty() && step.bytes().all(|byte| byte.is_ascii_digit()) {
        true => step.parse().ok(),
        false => None,
    }
}

/// The node a path of steps reaches, or `None`.
///
/// A step into a mapping is a key, and a step into an array is a decimal
/// index counted from 0. Any other step is a path the member cannot take.
///
/// The reader is [`crate::load`], because JSON is a subset of the YAML 1.2 core
/// schema that the loader already implements. This function and
/// [`join_pairs`] are therefore the whole of the JSON reading this crate adds,
/// and the escape table is `saphyr-parser`'s rather than one written here,
/// but for the one escape that table cannot read.
fn walk(document: &str, path: &[String]) -> Option<crate::span::Spanned<crate::value::Value>> {
    let joined = join_pairs(document).ok()?;
    let mut node = crate::load(&joined).ok()?;
    for step in path {
        let next = match &node.value {
            crate::value::Value::Seq(items) => items.get(index(step)?)?.clone(),
            other => other.as_map()?.get(step)?.clone(),
        };
        node = next;
    }
    Some(node)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_string_carries_every_character_a_summary_may_hold() {
        assert_eq!(
            Json::string("a \"quoted\" line\nand a tab\there").render(),
            "\"a \\\"quoted\\\" line\\nand a tab\\there\""
        );
        assert_eq!(Json::string("\u{1}").render(), "\"\\u0001\"");
        // DEL and C1 are control characters a terminal acts on, and JSON
        // escapes them without loss (#1970).
        assert_eq!(Json::string("\u{7f}").render(), "\"\\u007f\"");
        assert_eq!(Json::string("\u{9b}").render(), "\"\\u009b\"");
        assert_eq!(Json::string("\u{a0}").render(), "\"\u{a0}\"");
        // The loader of this crate refuses these two raw, and reads each escape
        // back (#2758). Their neighbor is a character YAML permits.
        let two = Json::string("a\u{fffe}b\u{ffff}c\u{fffd}");
        assert_eq!(two.render(), "\"a\\ufffeb\\uffffc\u{fffd}\"");
        let read = crate::load(&two.render()).expect("the loader reads it back");
        assert!(
            matches!(&read.value, crate::Value::Scalar(scalar)
                if scalar.text == "a\u{fffe}b\u{ffff}c\u{fffd}"),
            "{read:?}"
        );
        // The characters that reorder or break a line are escaped, and the
        // neighbors of each range are not (#2442).
        let reorders = "\u{61c}\u{200e}\u{200f}\u{2028}\u{2029}\u{202a}\u{202b}\u{202c}\
                        \u{202d}\u{202e}\u{2066}\u{2067}\u{2068}\u{2069}";
        let written = Json::string(reorders);
        assert_eq!(
            written.render(),
            "\"\\u061c\\u200e\\u200f\\u2028\\u2029\\u202a\\u202b\\u202c\\u202d\\u202e\
             \\u2066\\u2067\\u2068\\u2069\""
        );
        let read = crate::load(&written.render()).expect("the loader reads it back");
        assert!(
            matches!(&read.value, crate::Value::Scalar(scalar) if scalar.text == reorders),
            "{read:?}"
        );
        let beside = "\u{61b}\u{61d}\u{200d}\u{2010}\u{2027}\u{202f}\u{2065}\u{206a}";
        assert_eq!(Json::string(beside).render(), format!("\"{beside}\""));
        // An em dash is a character a rendered pointer holds, and it needs no
        // escape: JSON is Unicode, and a writer that escaped it would produce a
        // longer message that says the same thing.
        assert_eq!(Json::string("a — b").render(), "\"a — b\"");
    }

    #[test]
    fn an_object_keeps_the_order_it_was_written_in() {
        let value = Json::object([
            ("b", Json::Raw("1".to_string())),
            ("a", Json::Array(vec![Json::Bool(true)])),
        ]);
        assert_eq!(value.render(), "{\"b\":1,\"a\":[true]}");
    }

    /// The loader reads back what this writer emits, which is the property that
    /// makes one crate both halves of a protocol.
    #[test]
    fn the_yaml_loader_reads_what_this_writer_emits() {
        let message = Json::object([
            ("jsonrpc", Json::string("2.0")),
            ("id", Json::Raw("7".to_string())),
            (
                "params",
                Json::object([("task", Json::string("why is it this way"))]),
            ),
        ])
        .render();
        let read = crate::load(&message).expect("it reads");
        let map = read.value.as_map().expect("a mapping");
        assert_eq!(
            map.get("id")
                .and_then(|node| node.value.as_scalar())
                .map(|scalar| scalar.text.as_str()),
            Some("7")
        );
    }

    /// The payload a harness puts on a hook's standard input, in the three
    /// shapes the three positions read.
    const PAYLOAD: &str = r#"{
      "session_id": "abc",
      "hook_event_name": "PreToolUse",
      "stop_hook_active": true,
      "prompt": "why is the hook reading JSON with an interpreter",
      "tool_input": {
        "file_path": "/home/a/docs/spec/ai-integration.md",
        "command": "*** Begin Patch\n*** Update File: docs/spec/ai-integration.md\n"
      },
      "pointers": [],
      "matched": [{"purpose": "rationale"}],
      "waiting_on": null
    }"#;

    fn path(keys: &[&str]) -> Vec<String> {
        keys.iter().map(|key| key.to_string()).collect()
    }

    #[test]
    fn a_field_is_read_at_the_top_level_and_under_a_nested_member() {
        assert_eq!(
            field(PAYLOAD, &path(&["hook_event_name"])).as_deref(),
            Some("PreToolUse")
        );
        assert_eq!(
            field(PAYLOAD, &path(&["tool_input", "file_path"])).as_deref(),
            Some("/home/a/docs/spec/ai-integration.md")
        );
    }

    /// The flag the review position reads. The core schema resolves it, so the
    /// caller compares against `true` rather than against a quoted literal.
    #[test]
    fn a_boolean_reads_as_the_word_a_caller_compares_against() {
        assert_eq!(
            field(PAYLOAD, &path(&["stop_hook_active"])).as_deref(),
            Some("true")
        );
    }

    /// An escape the harness wrote is resolved by the loader, so the value the
    /// caller reads is the value the harness sent. The write position reads a
    /// patch out of this member and its header lines are separated by one.
    #[test]
    fn an_escape_is_resolved_rather_than_handed_back() {
        let command = field(PAYLOAD, &path(&["tool_input", "command"])).expect("it reads");
        assert!(command.contains('\n'), "the newline is a newline");
        assert!(command.contains("*** Update File: docs/spec/ai-integration.md"));
    }

    /// A harness may write a character outside the basic plane as two `\u`
    /// escapes, and the decisive case is the read of a different member: one
    /// emoji in a prompt must not lose the file name beside it (#2651).
    #[test]
    fn an_escaped_surrogate_pair_is_one_character_and_loses_no_other_member() {
        let payload = r#"{"prompt":"ship it \ud83d\ude80","tool_input":{"file_path":"docs/a.md"}}"#;
        assert_eq!(
            field(payload, &path(&["tool_input", "file_path"])).as_deref(),
            Some("docs/a.md")
        );
        assert_eq!(
            field(payload, &path(&["prompt"])).as_deref(),
            Some("ship it \u{1F680}")
        );
        // Either letter case of the hexadecimal digits, and both at once.
        for document in [
            r#"{"a":"\uD83D\uDE80"}"#,
            r#"{"a":"\uD83d\udE80"}"#,
            r#"{"a":"\ud83d\ude80"}"#,
        ] {
            assert_eq!(
                field(document, &path(&["a"])).as_deref(),
                Some("\u{1F680}"),
                "{document}"
            );
        }
        // The two ends of the range: U+10000 and U+10FFFF.
        assert_eq!(
            field(r#"{"a":"\ud800\udc00|\udbff\udfff"}"#, &path(&["a"])).as_deref(),
            Some("\u{10000}|\u{10FFFF}")
        );
        // Two pairs with text between them and after them.
        assert_eq!(
            field(r#"{"a":"x\ud83d\ude80y\ud83d\ude00z"}"#, &path(&["a"])).as_deref(),
            Some("x\u{1F680}y\u{1F600}z")
        );
        // A pair in a key is a key a step can name.
        assert_eq!(
            field(r#"{"\ud83d\ude80":1}"#, &path(&["\u{1F680}"])).as_deref(),
            Some("1")
        );
        assert_eq!(count(r#"{"a":["\ud83d\ude80"]}"#, &path(&["a"])), Some(1));
        assert_eq!(count(r#"{"a":["\ud83d\ude80"]}"#, &[]), Some(1));
    }

    /// One line for each scalar, in document order, and a character that the
    /// line needs for itself is an escape in a step and in a value.
    #[test]
    fn a_list_is_one_line_for_each_scalar_below_the_path() {
        assert_eq!(
            list(PAYLOAD, &path(&["matched"])).as_deref(),
            Some("0\tpurpose\trationale\n")
        );
        // Not sorted, a number as it was written, no line for a null, and an
        // empty string is a value.
        assert_eq!(
            list(
                r#"{"b":[1.50,null,[],{},[true]],"a":{"z":"","c":"x"}}"#,
                &[]
            )
            .as_deref(),
            Some("b\t0\t1.50\nb\t4\t0\ttrue\na\tz\t\na\tc\tx\n")
        );
        assert_eq!(
            list(r#"{"a\tb\\n":"c\\t\td\ne\rf"}"#, &[]).as_deref(),
            Some("a\\tb\\\\n\tc\\\\t\\td\\ne\\rf\n")
        );
        assert_eq!(
            list(r#"{"a":["\ud83d\ude80"]}"#, &path(&["a"])).as_deref(),
            Some("0\t\u{1F680}\n")
        );
    }

    /// An empty collection holds no scalar, and a path that reaches no
    /// collection reaches nothing: `count` tells the two apart the same way.
    #[test]
    fn a_list_of_nothing_is_not_a_path_that_reaches_nothing() {
        assert_eq!(list(PAYLOAD, &path(&["pointers"])).as_deref(), Some(""));
        for steps in [
            &["session_id"][..],
            &["waiting_on"],
            &["nosuch"],
            &["matched", "1"],
        ] {
            assert_eq!(list(PAYLOAD, &path(steps)), None, "{steps:?}");
            assert_eq!(count(PAYLOAD, &path(steps)), None, "{steps:?}");
        }
        assert_eq!(list("7", &[]), None);
        assert_eq!(list("{", &[]), None);
    }

    /// Half of a pair stands for no character, so the document gives nothing,
    /// and the escape is named as it was written, for the caller that says
    /// why. The second half of each row is a member the pass must not read as
    /// the partner.
    #[test]
    fn half_of_a_surrogate_pair_is_refused_and_named() {
        for (document, named) in [
            // A lone high, at the end of the string and before other text.
            (r#"{"a":"\ud83d"}"#, r"\ud83d"),
            (r#"{"a":"\uD83D rocket"}"#, r"\uD83D"),
            // A lone low.
            (r#"{"a":"\ude80"}"#, r"\ude80"),
            // A high and then an escape that is not a low.
            (r#"{"a":"\ud83d\u0041"}"#, r"\ud83d"),
            // Two highs.
            (r#"{"a":"\ud83d\ud83d"}"#, r"\ud83d"),
            // A low and then a high: the wrong order is two halves.
            (r#"{"a":"\ude80\ud83d"}"#, r"\ude80"),
            // A high whose low is in another string.
            (r#"{"a":"\ud83d","b":"\ude80"}"#, r"\ud83d"),
            // A high, and a low one character too late.
            (r#"{"a":"\ud83d \ude80"}"#, r"\ud83d"),
            // The edges of the two ranges.
            (r#"{"a":"\udbff"}"#, r"\udbff"),
            (r#"{"a":"\udc00"}"#, r"\udc00"),
            (r#"{"a":"\udfff"}"#, r"\udfff"),
            (r#"{"a":"\ud800\udbff"}"#, r"\ud800"),
            // A good pair first does not excuse the half after it.
            (r#"{"a":"\ud83d\ude80\ud83d"}"#, r"\ud83d"),
            // The half is in a member the path does not read.
            (r#"{"b":"\ud83d","a":"x"}"#, r"\ud83d"),
        ] {
            assert_eq!(field(document, &path(&["a"])), None, "{document}");
            assert_eq!(count(document, &[]), None, "{document}");
            assert_eq!(list(document, &[]), None, "{document}");
            assert_eq!(
                unpaired_surrogate(document).as_deref(),
                Some(named),
                "{document}"
            );
        }
    }

    /// What the pass leaves alone. An escaped backslash starts no `\u` escape,
    /// an escape just outside the surrogate range is the loader's to read, and
    /// a document with no pair in it reads as it did.
    #[test]
    fn the_pair_pass_reads_nothing_that_is_not_a_surrogate_escape() {
        // Twelve characters, and the reader that joins pairs without counting
        // backslashes prints one.
        assert_eq!(
            field(r#"{"a":"\\ud83d\\ude80"}"#, &path(&["a"])).as_deref(),
            Some(r"\ud83d\ude80")
        );
        assert_eq!(unpaired_surrogate(r#"{"a":"\\ud83d"}"#), None);
        // Four hexadecimal digits after an escape that is not `\u` are text.
        // The second member holds a `\u`, so the pass reads the document.
        assert_eq!(
            field(r#"{"a":"\\d83d\"de80","b":"\u0041"}"#, &path(&["a"])).as_deref(),
            Some("\\d83d\"de80")
        );
        // An escaped backslash and then a real pair.
        assert_eq!(
            field(r#"{"a":"\\\ud83d\ude80"}"#, &path(&["a"])).as_deref(),
            Some("\\\u{1F680}")
        );
        // An escaped quote does not close the string before the pair.
        assert_eq!(
            field(r#"{"a":"\"\ud83d\ude80"}"#, &path(&["a"])).as_deref(),
            Some("\"\u{1F680}")
        );
        assert_eq!(
            unpaired_surrogate(r#"{"a":"\"\ud83d"}"#).as_deref(),
            Some(r"\ud83d")
        );
        // The code points on each side of the surrogate range are characters.
        assert_eq!(
            field(r#"{"a":"\ud7ff\ue000"}"#, &path(&["a"])).as_deref(),
            Some("\u{D7FF}\u{E000}")
        );
        assert_eq!(unpaired_surrogate(r#"{"a":"\ud7ff\ue000"}"#), None);
        // A basic-plane escape beside a pair, on each side of it.
        assert_eq!(
            field(r#"{"a":"\u00e9\ud83d\ude80\u20ac"}"#, &path(&["a"])).as_deref(),
            Some("\u{e9}\u{1F680}\u{20ac}")
        );
        // Text with no escape in it, and a character written as itself.
        assert_eq!(unpaired_surrogate(PAYLOAD), None);
        assert_eq!(unpaired_surrogate("{not json"), None);
        assert_eq!(
            field("{\"a\":\"\u{1F680}\"}", &path(&["a"])).as_deref(),
            Some("\u{1F680}")
        );
        // A character of more than one byte after a backslash is skipped
        // whole, and the pair after it is still joined.
        assert_eq!(
            join_pairs("{\"a\":\"\\\u{e9}\\ud83d\\ude80\"}").as_deref(),
            Ok("{\"a\":\"\\\u{e9}\u{1F680}\"}")
        );
        // A document with no `\u` in it is the same text, not a copy of it.
        assert!(matches!(
            join_pairs(PAYLOAD),
            Ok(std::borrow::Cow::Borrowed(text)) if text == PAYLOAD
        ));
        // Outside a double-quoted string the pass reads no escape.
        assert_eq!(unpaired_surrogate(r"a: \ud83d"), None);
        // A string that closed is closed: the text after it is outside one.
        assert_eq!(unpaired_surrogate(r#"{"a": \ud83d}"#), None);
        assert_eq!(unpaired_surrogate(r#"{"a":"x", "b": \ude80}"#), None);
    }

    /// The six ways a read reaches no scalar, which a caller treats alike.
    #[test]
    fn every_way_a_read_reaches_no_scalar_is_one_answer() {
        assert_eq!(field(PAYLOAD, &path(&["absent"])), None);
        assert_eq!(field(PAYLOAD, &path(&["tool_input", "absent"])), None);
        // A step of the path that is not a mapping.
        assert_eq!(field(PAYLOAD, &path(&["session_id", "deeper"])), None);
        // A member that is a collection rather than a scalar.
        assert_eq!(field(PAYLOAD, &path(&["tool_input"])), None);
        assert_eq!(field(PAYLOAD, &path(&["pointers"])), None);
        // Null is absent, and not the word `null`.
        assert_eq!(field(PAYLOAD, &path(&["waiting_on"])), None);
        // A document that will not parse.
        assert_eq!(field("{not json", &path(&["hook_event_name"])), None);
    }

    /// An empty array and an absent member are different facts about a message,
    /// and the count is what tells them apart.
    #[test]
    fn a_count_tells_an_empty_collection_from_an_absent_one() {
        assert_eq!(count(PAYLOAD, &path(&["pointers"])), Some(0));
        assert_eq!(count(PAYLOAD, &path(&["matched"])), Some(1));
        assert_eq!(count(PAYLOAD, &path(&["tool_input"])), Some(2));
        assert_eq!(count(PAYLOAD, &path(&["absent"])), None);
        assert_eq!(count(PAYLOAD, &path(&["session_id"])), None);
    }

    /// A decimal step indexes an array, so a caller can read each element of
    /// one without parsing a rendered list. Every other step on an array is a
    /// path the member cannot take, and it is the same one answer.
    #[test]
    fn a_decimal_step_indexes_an_array_and_every_other_step_on_one_reaches_nothing() {
        assert_eq!(
            field(PAYLOAD, &path(&["matched", "0", "purpose"])).as_deref(),
            Some("rationale")
        );
        assert_eq!(count(PAYLOAD, &path(&["matched", "0"])), Some(1));
        // An index past the end.
        assert_eq!(field(PAYLOAD, &path(&["matched", "1", "purpose"])), None);
        assert_eq!(count(PAYLOAD, &path(&["matched", "1"])), None);
        assert_eq!(count(PAYLOAD, &path(&["pointers", "0"])), None);
        // A step that is not a decimal index.
        assert_eq!(field(PAYLOAD, &path(&["matched", "x"])), None);
        assert_eq!(field(PAYLOAD, &path(&["matched", "-1", "purpose"])), None);
        assert_eq!(field(PAYLOAD, &path(&["matched", "+0", "purpose"])), None);
        assert_eq!(field(PAYLOAD, &path(&["matched", " 0", "purpose"])), None);
        assert_eq!(field(PAYLOAD, &path(&["matched", "0x0", "purpose"])), None);
        assert_eq!(field(PAYLOAD, &path(&["matched", "", "purpose"])), None);
        // A leading zero is the same number, as the interface contract states.
        assert_eq!(
            field(PAYLOAD, &path(&["matched", "00", "purpose"])).as_deref(),
            Some("rationale")
        );
        assert_eq!(field(PAYLOAD, &path(&["matched", "01", "purpose"])), None);
        // An index past the largest `usize` is past the end, not an error.
        assert_eq!(
            field(
                PAYLOAD,
                &path(&["matched", "99999999999999999999999", "purpose"])
            ),
            None
        );
        // An element that is an object is not a scalar.
        assert_eq!(field(PAYLOAD, &path(&["matched", "0"])), None);
        // A decimal step into a mapping is still a key, and here an absent one.
        assert_eq!(field(PAYLOAD, &path(&["tool_input", "0"])), None);
    }

    /// The writer and the reader are the two halves the hooks use, and a value
    /// that survives both is a value a hook may put on the wire.
    #[test]
    fn a_quoted_value_reads_back_as_itself() {
        let reason =
            "`docs/a.md` is a new document — run `headwater new`.\n\tIt \"refuses\" first.";
        let message = Json::object([("reason", Json::string(reason))]).render();
        assert_eq!(field(&message, &path(&["reason"])).as_deref(), Some(reason));
    }
}
