// SPDX-License-Identifier: Apache-2.0
//! A reader of JSON as RFC 8259 writes it, for a document this engine did not
//! write.
//!
//! `headwater_yaml::json` reads JSON through the YAML loader, which serves a
//! payload that a harness wrote for this engine. A release index comes from a
//! location, and an installer acts on it, so its reader has to agree with every
//! other JSON reader about what the document is. The YAML loader does not: it
//! refuses a surrogate pair written as two `\u` escapes, which Python's
//! `json.dumps` writes by default, and it reads block YAML, a trailing comma,
//! a comment and `0x1` (the verifier of #1607 measured each one, 2026-12-23).
//!
//! This reader differs from the grammar in three places, and
//! [the contract](../../../../docs/interfaces/headwater-releases.md) states
//! each one:
//!
//! - **A member stated twice in one object is refused.** RFC 8259 says the
//!   names should be unique and leaves the behavior open. Two readers that
//!   each keep a different one would read two digests from one index.
//! - **Nesting stops at [`MAX_DEPTH`].** The index is five levels deep.
//! - **An escape that is half of a surrogate pair is refused**, because the
//!   text it stands for is not Unicode.
//!
//! A byte order mark before the document is skipped.

/// The most arrays and objects that one value may be inside.
pub const MAX_DEPTH: usize = 64;

/// One JSON value. A number keeps the text that it was written with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Null,
    Bool(bool),
    Number(String),
    String(String),
    Array(Vec<Value>),
    /// In the order of the document.
    Object(Vec<(String, Value)>),
}

impl Value {
    /// The members of an object.
    #[must_use]
    pub fn as_object(&self) -> Option<&[(String, Value)]> {
        match self {
            Value::Object(members) => Some(members),
            _ => None,
        }
    }

    /// The elements of an array.
    #[must_use]
    pub fn as_array(&self) -> Option<&[Value]> {
        match self {
            Value::Array(items) => Some(items),
            _ => None,
        }
    }

    /// The text of a string.
    #[must_use]
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::String(text) => Some(text),
            _ => None,
        }
    }
}

/// The member `key` of an object's members.
#[must_use]
pub fn get<'a>(members: &'a [(String, Value)], key: &str) -> Option<&'a Value> {
    members
        .iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value)
}

/// Read one JSON document.
///
/// # Errors
///
/// The reason the text is not JSON, with the byte it was found at.
pub fn parse(text: &str) -> Result<Value, String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut reader = Reader {
        bytes: text.as_bytes(),
        at: 0,
    };
    reader.blank();
    let value = reader.value(0)?;
    reader.blank();
    match reader.at == reader.bytes.len() {
        true => Ok(value),
        false => Err(reader.wrong("text after the end of the document")),
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn wrong(&self, what: &str) -> String {
        format!("{what} at byte {}", self.at)
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    /// Skip the four characters that JSON reads as white space.
    fn blank(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.at += 1;
        }
    }

    /// Take `word` when the text continues with it.
    fn word(&mut self, word: &str) -> bool {
        let found = self.bytes[self.at..].starts_with(word.as_bytes());
        if found {
            self.at += word.len();
        }
        found
    }

    fn value(&mut self, depth: usize) -> Result<Value, String> {
        match self.peek() {
            Some(b'{') => self.object(depth),
            Some(b'[') => self.array(depth),
            Some(b'"') => self.string().map(Value::String),
            Some(b'-' | b'0'..=b'9') => self.number().map(Value::Number),
            _ if self.word("true") => Ok(Value::Bool(true)),
            _ if self.word("false") => Ok(Value::Bool(false)),
            _ if self.word("null") => Ok(Value::Null),
            Some(_) => Err(self.wrong("a character that starts no JSON value")),
            None => Err(self.wrong("the document ends where a value is needed")),
        }
    }

    /// Step into an array or an object, or refuse past the bound.
    fn open(&mut self, depth: usize) -> Result<(), String> {
        if depth >= MAX_DEPTH {
            return Err(self.wrong(&format!("a value nested more than {MAX_DEPTH} deep")));
        }
        self.at += 1;
        self.blank();
        Ok(())
    }

    /// After one element: `true` at the closing byte, `false` after a comma.
    fn closes(&mut self, close: u8) -> Result<bool, String> {
        self.blank();
        match self.peek() {
            Some(byte) if byte == close => {
                self.at += 1;
                Ok(true)
            }
            Some(b',') => {
                self.at += 1;
                self.blank();
                Ok(false)
            }
            _ => Err(self.wrong("neither a comma nor the end of the array or object")),
        }
    }

    fn array(&mut self, depth: usize) -> Result<Value, String> {
        self.open(depth)?;
        let mut items = Vec::new();
        if self.peek() == Some(b']') {
            self.at += 1;
            return Ok(Value::Array(items));
        }
        loop {
            items.push(self.value(depth + 1)?);
            if self.closes(b']')? {
                return Ok(Value::Array(items));
            }
        }
    }

    fn object(&mut self, depth: usize) -> Result<Value, String> {
        self.open(depth)?;
        let mut members: Vec<(String, Value)> = Vec::new();
        // A set, and not a scan of `members`: a scan is quadratic, and an
        // object of 380,000 names under the 4 MiB bound of the fetch held the
        // verb for minutes (the verifier of #1607, 2026-12-23).
        let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
        if self.peek() == Some(b'}') {
            self.at += 1;
            return Ok(Value::Object(members));
        }
        loop {
            if self.peek() != Some(b'"') {
                return Err(self.wrong("no member name, which is a string"));
            }
            let name = self.string()?;
            if !seen.insert(name.clone()) {
                return Err(self.wrong(&format!("the member `{name}` stated twice in one object")));
            }
            self.blank();
            if self.peek() != Some(b':') {
                return Err(self.wrong("no colon after a member name"));
            }
            self.at += 1;
            self.blank();
            let value = self.value(depth + 1)?;
            members.push((name, value));
            if self.closes(b'}')? {
                return Ok(Value::Object(members));
            }
        }
    }

    fn number(&mut self) -> Result<String, String> {
        let start = self.at;
        if self.peek() == Some(b'-') {
            self.at += 1;
        }
        match self.peek() {
            Some(b'0') => self.at += 1,
            Some(b'1'..=b'9') => self.digits(),
            _ => return Err(self.wrong("no digit in a number")),
        }
        if self.peek() == Some(b'.') {
            self.at += 1;
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(self.wrong("no digit after the point of a number"));
            }
            self.digits();
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.at += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.at += 1;
            }
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(self.wrong("no digit in the exponent of a number"));
            }
            self.digits();
        }
        // A number ends at white space, a comma, a closing byte or the end.
        // `0x1` and `01` therefore stop here with text left over.
        match self.peek() {
            None | Some(b' ' | b'\t' | b'\n' | b'\r' | b',' | b']' | b'}') => {
                Ok(String::from_utf8_lossy(&self.bytes[start..self.at]).into_owned())
            }
            Some(_) => Err(self.wrong("a character that no number holds")),
        }
    }

    fn digits(&mut self) {
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.at += 1;
        }
    }

    /// Four hexadecimal digits of a `\u` escape.
    fn hex4(&mut self) -> Result<u32, String> {
        let digits = self
            .bytes
            .get(self.at..self.at + 4)
            .and_then(|four| std::str::from_utf8(four).ok())
            .filter(|four| four.bytes().all(|byte| byte.is_ascii_hexdigit()))
            .ok_or_else(|| self.wrong("a `\\u` escape without four hexadecimal digits"))?;
        let unit = u32::from_str_radix(digits, 16)
            .map_err(|_| self.wrong("a `\\u` escape without four hexadecimal digits"))?;
        self.at += 4;
        Ok(unit)
    }

    /// The character of a `\u` escape, which is two escapes for a character
    /// outside the basic plane.
    fn escaped(&mut self) -> Result<char, String> {
        let half = "a `\\u` escape that is half of a surrogate pair";
        let first = self.hex4()?;
        let scalar = match first {
            0xD800..=0xDBFF => {
                if !self.word("\\u") {
                    return Err(self.wrong(half));
                }
                let second = self.hex4()?;
                if !(0xDC00..=0xDFFF).contains(&second) {
                    return Err(self.wrong(half));
                }
                0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00)
            }
            0xDC00..=0xDFFF => return Err(self.wrong(half)),
            other => other,
        };
        char::from_u32(scalar).ok_or_else(|| self.wrong(half))
    }

    fn string(&mut self) -> Result<String, String> {
        self.at += 1;
        let mut text = String::new();
        loop {
            let start = self.at;
            while !matches!(self.peek(), None | Some(b'"' | b'\\' | 0x00..=0x1F)) {
                self.at += 1;
            }
            // The input is a `str` and every stop is an ASCII byte, so the run
            // between two stops is whole characters.
            text.push_str(&String::from_utf8_lossy(&self.bytes[start..self.at]));
            match self.peek() {
                None => return Err(self.wrong("the document ends inside a string")),
                Some(b'"') => {
                    self.at += 1;
                    return Ok(text);
                }
                Some(b'\\') => {
                    self.at += 1;
                    let escape = self.peek();
                    self.at += 1;
                    text.push(match escape {
                        Some(b'"') => '"',
                        Some(b'\\') => '\\',
                        Some(b'/') => '/',
                        Some(b'b') => '\u{8}',
                        Some(b'f') => '\u{c}',
                        Some(b'n') => '\n',
                        Some(b'r') => '\r',
                        Some(b't') => '\t',
                        Some(b'u') => self.escaped()?,
                        _ => {
                            self.at -= 1;
                            return Err(self.wrong("an escape that JSON does not have"));
                        }
                    });
                }
                Some(_) => return Err(self.wrong("a raw control character in a string")),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn string(text: &str) -> Value {
        Value::String(text.to_string())
    }

    fn number(text: &str) -> Value {
        Value::Number(text.to_string())
    }

    #[test]
    fn every_kind_of_value_reads_as_the_grammar_writes_it() {
        assert_eq!(parse("null"), Ok(Value::Null));
        assert_eq!(parse("true"), Ok(Value::Bool(true)));
        assert_eq!(parse("false"), Ok(Value::Bool(false)));
        assert_eq!(parse("\"a\""), Ok(string("a")));
        assert_eq!(parse("[]"), Ok(Value::Array(vec![])));
        assert_eq!(parse("{}"), Ok(Value::Object(vec![])));
        assert_eq!(parse("[ ]"), Ok(Value::Array(vec![])));
        assert_eq!(parse("{ }"), Ok(Value::Object(vec![])));
        // Two names that differ in letter case are two members.
        assert_eq!(
            parse("{\"a\":1,\"A\":2}"),
            Ok(Value::Object(vec![
                ("a".to_string(), number("1")),
                ("A".to_string(), number("2")),
            ]))
        );
        assert_eq!(
            parse(" \t\r\n[1 , \"b\",[null] ,{\"k\" : true}]\n"),
            Ok(Value::Array(vec![
                number("1"),
                string("b"),
                Value::Array(vec![Value::Null]),
                Value::Object(vec![("k".to_string(), Value::Bool(true))]),
            ]))
        );
        assert_eq!(
            parse("{\"b\": 1, \"a\": {\"c\": []}}"),
            Ok(Value::Object(vec![
                ("b".to_string(), number("1")),
                (
                    "a".to_string(),
                    Value::Object(vec![("c".to_string(), Value::Array(vec![]))])
                ),
            ]))
        );
    }

    #[test]
    fn a_number_keeps_its_text_and_only_the_grammar_s_numbers_read() {
        for text in [
            "0", "-0", "1", "-12", "10", "1.5", "0.05", "1e3", "1E3", "1e+3", "1e-3", "-1.25e10",
        ] {
            assert_eq!(parse(text), Ok(number(text)), "{text}");
        }
        for text in [
            "0x1", "01", "-", "+1", "1.", ".5", "1e", "1e+", "--1", "1.e3", "1a", "-a", "1.5.5",
            "00", "1 2",
        ] {
            assert!(parse(text).is_err(), "`{text}` read as a number");
        }
        assert_eq!(
            parse("[1,2]"),
            Ok(Value::Array(vec![number("1"), number("2")]))
        );
        assert_eq!(parse("[1]"), Ok(Value::Array(vec![number("1")])));
        assert_eq!(
            parse("{\"a\":1}"),
            Ok(Value::Object(vec![("a".to_string(), number("1"))]))
        );
        assert_eq!(parse("1\t"), Ok(number("1")));
        assert_eq!(parse("1\r"), Ok(number("1")));
        assert_eq!(parse("1\n"), Ok(number("1")));
    }

    #[test]
    fn a_string_resolves_every_escape_the_grammar_has() {
        assert_eq!(
            parse(r#""\" \\ \/ \b \f \n \r \t \u0041 \u00e9 \u20AC""#),
            Ok(string("\" \\ / \u{8} \u{c} \n \r \t A \u{e9} \u{20ac}"))
        );
        // A character outside the basic plane, as Python's `json.dumps` writes
        // it by default, and as it stands.
        assert_eq!(parse(r#""\ud83d\ude80""#), Ok(string("\u{1f680}")));
        assert_eq!(parse(r#""\uD83D\uDE80""#), Ok(string("\u{1f680}")));
        assert_eq!(parse("\"\u{1f680}\""), Ok(string("\u{1f680}")));
        assert_eq!(parse(r#""\ud800\udc00""#), Ok(string("\u{10000}")));
        assert_eq!(parse(r#""\udbff\udfff""#), Ok(string("\u{10ffff}")));
        // JSON forbids only the characters below U+0020 in a string.
        assert_eq!(
            parse("\"\u{7f}\u{fffe}\u{20}\""),
            Ok(string("\u{7f}\u{fffe} "))
        );
        assert_eq!(parse(r#""\u0000""#), Ok(string("\u{0}")));
        assert_eq!(parse(r#""\ud7ff\ue000""#), Ok(string("\u{d7ff}\u{e000}")));
        assert_eq!(parse("\"aé\\nb\""), Ok(string("aé\nb")));
    }

    #[test]
    fn what_is_not_json_is_refused_with_the_reason_and_the_byte() {
        let cases = [
            ("", "ends where a value is needed at byte 0"),
            ("   ", "ends where a value is needed at byte 3"),
            ("format: 1\n", "starts no JSON value at byte 0"),
            ("{\"a\": 1,}", "no member name, which is a string at byte 8"),
            ("[1,]", "starts no JSON value at byte 3"),
            (
                "{\"a\": 1} # note",
                "text after the end of the document at byte 9",
            ),
            (
                "{\"a\": 1}{}",
                "text after the end of the document at byte 8",
            ),
            ("{\"a\": 0x1}", "a character that no number holds at byte 7"),
            ("{a: 1}", "no member name, which is a string at byte 1"),
            ("{\"a\" 1}", "no colon after a member name at byte 5"),
            (
                "{\"a\": 1 \"b\": 2}",
                "neither a comma nor the end of the array or object at byte 8",
            ),
            (
                "[1 2]",
                "neither a comma nor the end of the array or object at byte 3",
            ),
            (
                "[1",
                "neither a comma nor the end of the array or object at byte 2",
            ),
            (
                "{\"a\": 1, \"a\": 2}",
                "the member `a` stated twice in one object at byte 12",
            ),
            (
                "{\"a\":1,\"b\":2,\"a\":3}",
                "the member `a` stated twice in one object at byte 16",
            ),
            ("\"a", "ends inside a string at byte 2"),
            ("\"a\tb\"", "a raw control character in a string at byte 2"),
            (
                "\"a\u{1f}b\"",
                "a raw control character in a string at byte 2",
            ),
            ("\"\\x41\"", "an escape that JSON does not have at byte 2"),
            ("\"\\", "an escape that JSON does not have at byte 2"),
            ("\"\\u12\"", "without four hexadecimal digits at byte 3"),
            ("\"\\u12g4\"", "without four hexadecimal digits at byte 3"),
            ("\"\\u+123\"", "without four hexadecimal digits at byte 3"),
            ("\"\\ud83d\"", "half of a surrogate pair at byte 7"),
            ("\"\\ud83dx\"", "half of a surrogate pair at byte 7"),
            ("\"\\ud83d\\u0041\"", "half of a surrogate pair at byte 13"),
            ("\"\\ud83d\\ud83d\"", "half of a surrogate pair at byte 13"),
            ("\"\\ude80\"", "half of a surrogate pair at byte 7"),
            ("\"\\udfff\"", "half of a surrogate pair at byte 7"),
            ("\"\\udc00\"", "half of a surrogate pair at byte 7"),
            ("tru", "starts no JSON value at byte 0"),
            ("True", "starts no JSON value at byte 0"),
            ("nul", "starts no JSON value at byte 0"),
            ("'a'", "starts no JSON value at byte 0"),
            ("[1]\u{b}", "text after the end of the document at byte 3"),
        ];
        for (text, why) in cases {
            match parse(text) {
                Ok(value) => panic!("{text:?} read as {value:?}"),
                Err(found) => assert!(found.ends_with(why), "{text:?}: {found:?}, not {why:?}"),
            }
        }
    }

    #[test]
    fn nesting_reads_to_the_bound_and_is_refused_one_past_it() {
        let nested = |depth: usize| format!("{}{}", "[".repeat(depth), "]".repeat(depth));
        assert!(parse(&nested(MAX_DEPTH)).is_ok());
        let refused = parse(&nested(MAX_DEPTH + 1)).expect_err("past the bound");
        assert_eq!(
            refused,
            format!("a value nested more than 64 deep at byte {MAX_DEPTH}")
        );
        let objects = |depth: usize| format!("{}1{}", "{\"a\":".repeat(depth), "}".repeat(depth));
        assert!(parse(&objects(MAX_DEPTH)).is_ok());
        assert!(parse(&objects(MAX_DEPTH + 1)).is_err());
        // The bound is on the depth, and not on how many values a document has.
        let wide = format!("[{}[]]", "[],".repeat(200));
        assert!(parse(&wide).is_ok());
    }

    /// The cost of an object is linear in its members. With a scan of the
    /// earlier members for each new one, this document takes minutes, and it
    /// is under the 4 MiB that a fetch returns.
    #[test]
    fn an_object_of_two_hundred_thousand_members_reads_in_seconds() {
        let names: Vec<String> = (0..200_000).map(|n| format!("\"{n:06}\":0")).collect();
        let text = format!("{{\"x\":{{{}}}}}", names.join(","));
        let began = std::time::Instant::now();
        let read = parse(&text).expect("it is JSON");
        let spent = began.elapsed();
        let inner = read
            .as_object()
            .and_then(|top| get(top, "x"))
            .and_then(Value::as_object);
        assert_eq!(inner.map(<[_]>::len), Some(200_000));
        assert!(spent.as_secs() < 30, "200,000 members took {spent:?}");
    }

    #[test]
    fn a_byte_order_mark_before_the_document_is_skipped_and_one_inside_is_not() {
        assert_eq!(parse("\u{feff}[1]"), Ok(Value::Array(vec![number("1")])));
        assert!(parse("[\u{feff}1]").is_err());
        assert!(parse("\u{feff}\u{feff}[1]").is_err());
    }

    #[test]
    fn the_readers_of_a_value_answer_for_their_own_kind_alone() {
        let object = parse("{\"a\": \"x\", \"b\": [1]}").expect("it reads");
        let members = object.as_object().expect("an object");
        assert_eq!(get(members, "a"), Some(&string("x")));
        assert_eq!(get(members, "a").and_then(Value::as_str), Some("x"));
        assert_eq!(
            get(members, "b").and_then(Value::as_array),
            Some(&[number("1")][..])
        );
        assert_eq!(get(members, "c"), None);
        assert_eq!(get(members, "A"), None);
        assert!(object.as_array().is_none() && object.as_str().is_none());
        assert!(get(members, "a").is_some_and(|value| value.as_object().is_none()));
        assert!(get(members, "b").is_some_and(|value| value.as_str().is_none()));
        assert!(number("1").as_str().is_none());
    }
}
