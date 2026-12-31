// SPDX-License-Identifier: Apache-2.0
//! The resolved taxonomy written back out, in one canonical form.
//!
//! Two things need this. A round-trip fixture needs a text to load again, which
//! is how a resolver demonstrates that its result is a taxonomy source and not
//! an internal structure that happens to answer questions
//! ([the check layer](../../../../docs/spec/check-layer.md#the-correctness-roots)).
//! And the lock is this text with a hash over it, which is
//! [#51](https://github.com/headwater-ai/headwater/issues/51).
//!
//! Declaration order is kept, because [the taxonomy model](../../../../docs/spec/taxonomy-model.md#customization-by-composition)
//! wants a resolution result that "is reproducible and reviewable in a diff",
//! and a writer that sorted keys would move half the file whenever an overlay
//! added a declaration in the middle.
//!
//! A scalar is written plain where every character allows it and double-quoted
//! otherwise. Nothing here decides a type: [Q2](../../../../docs/spec/decisions.md#q2--schema-format)
//! rules that types come from the meta-schema, so `no` is written back as `no`
//! and reads back as the string it was.

use headwater_yaml::{Mapping, Scalar, Value};

/// The resolved taxonomy as a source that loads to the same tree.
pub fn render(map: &Mapping) -> String {
    let mut out = String::new();
    mapping(map, 0, &mut out);
    out
}

/// One value written the way [`render`] writes it: no key above it, no
/// indentation of its own, and no trailing newline.
///
/// What a report shows when it puts two declarations side by side, so that a
/// reader compares the text the two sources resolve to rather than the bytes
/// their authors typed. The lock never calls it: a lock holds a whole mapping
/// and [`render`] is the writer for that.
pub fn value(value: &Value) -> String {
    let mut out = String::new();
    match value {
        Value::Scalar(scalar) => return write_scalar(scalar),
        Value::Map(inner) if inner.is_empty() => return String::from("{}"),
        Value::Seq(items) if items.is_empty() => return String::from("[]"),
        Value::Map(inner) => mapping(inner, 0, &mut out),
        Value::Seq(items) => sequence(items, 0, &mut out),
    }
    out.truncate(out.trim_end_matches('\n').len());
    out
}

/// One value on one line, in the flow form of YAML, for a message that names
/// it. It loads back to a value that is [`crate::merge::same`], with the
/// members in the order of the source, because `same` reads that order.
///
/// A plain scalar of [`scalar_text`] holds no comma, colon, brace or bracket,
/// so the rule of the block form is safe here too.
pub fn flow(value: &Value) -> String {
    match value {
        Value::Scalar(scalar) => write_scalar(scalar),
        Value::Map(inner) => {
            let members: Vec<String> = inner
                .iter()
                .map(|entry| {
                    let key = scalar_text(&entry.key.value);
                    format!("{key}: {}", flow(&entry.value.value))
                })
                .collect();
            format!("{{{}}}", members.join(", "))
        }
        Value::Seq(items) => {
            let items: Vec<String> = items.iter().map(|item| flow(&item.value)).collect();
            format!("[{}]", items.join(", "))
        }
    }
}

fn mapping(map: &Mapping, indent: usize, out: &mut String) {
    for entry in map {
        let pad = " ".repeat(indent);
        out.push_str(&format!("{pad}{}:", scalar_text(&entry.key.value)));
        match &entry.value.value {
            Value::Scalar(scalar) => out.push_str(&format!(" {}\n", write_scalar(scalar))),
            Value::Map(inner) if inner.is_empty() => out.push_str(" {}\n"),
            Value::Seq(items) if items.is_empty() => out.push_str(" []\n"),
            Value::Map(inner) => {
                out.push('\n');
                mapping(inner, indent + 2, out);
            }
            Value::Seq(items) => {
                out.push('\n');
                sequence(items, indent + 2, out);
            }
        }
    }
}

fn sequence(items: &[headwater_yaml::Spanned<Value>], indent: usize, out: &mut String) {
    let pad = " ".repeat(indent);
    for item in items {
        match &item.value {
            Value::Scalar(scalar) => out.push_str(&format!("{pad}- {}\n", write_scalar(scalar))),
            Value::Map(inner) if inner.is_empty() => out.push_str(&format!("{pad}- {{}}\n")),
            Value::Seq(inner) if inner.is_empty() => out.push_str(&format!("{pad}- []\n")),
            Value::Map(inner) => {
                // The first member rides on the dash, which is what a reader of
                // a diff expects to see and what every hand-written source in
                // this repository does.
                let mut body = String::new();
                mapping(inner, indent + 2, &mut body);
                out.push_str(&hang(&body, indent));
            }
            Value::Seq(inner) => {
                let mut body = String::new();
                sequence(inner, indent + 2, &mut body);
                out.push_str(&hang(&body, indent));
            }
        }
    }
}

/// Put a `- ` in front of the first line of an already indented block.
fn hang(body: &str, indent: usize) -> String {
    let pad = " ".repeat(indent);
    match body.strip_prefix(&" ".repeat(indent + 2)) {
        Some(rest) => format!("{pad}- {rest}"),
        None => format!("{pad}-\n{body}"),
    }
}

fn write_scalar(scalar: &Scalar) -> String {
    scalar_text(&scalar.text)
}

fn scalar_text(text: &str) -> String {
    if is_plain(text) {
        return text.to_string();
    }
    quoted(text)
}

/// Any text as a double-quoted YAML scalar that loads back to the same string.
///
/// The one implementation, because a second one is how the two disagree. This
/// writer and `headwater infer`'s payload emitter both need it, and the payload
/// emitter had its own copy that escaped `"` and `\` alone.
///
/// # Escaped by category, after four routes were found by running the binary
///
/// A review of [#455](https://github.com/headwater-ai/headwater/issues/455)
/// reached three of them through `headwater infer`: a newline in `--owner`, a
/// `}` in a document's filename, and a comma in one, the last of which
/// truncated the value and exited 0. Repairing the payload emitter exposed a
/// fourth here, and it was the worst of the four: a carriage return in an owner
/// wrote a lock that **no later command could read**, with `infer --write`
/// still exiting 0, because this function escaped `\n` and `\t` and let a `\r`
/// through raw.
///
/// So the set is a category rather than the characters somebody noticed.
/// [`char::is_control`] is the whole C0 and C1 range, which is every character
/// that is always two hexadecimal digits, and `U+2028` and `U+2029` are the two
/// line breaks YAML reads outside it.
pub fn quoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for found in text.chars() {
        match found {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{2028}' | '\u{2029}' => out.push_str(&format!("\\u{:04x}", found as u32)),
            other if other.is_control() => out.push_str(&format!("\\x{:02x}", other as u32)),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

/// Whether a text may be written with no quotation marks.
///
/// The set is deliberately small. A writer that tried to keep every plain form
/// a hand-written source uses would have to reimplement the YAML resolver's
/// ambiguity rules, and the cost of quoting a value that did not need it is one
/// pair of characters in a diff.
fn is_plain(text: &str) -> bool {
    let mut characters = text.chars();
    let Some(first) = characters.next() else {
        return false;
    };
    if !(first.is_ascii_alphanumeric() || first == '_') {
        return false;
    }
    text.chars()
        .all(|found| found.is_ascii_alphanumeric() || matches!(found, '_' | '-' | '.' | '/' | '+'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::merge::same;

    fn round_trip(source: &str) {
        let loaded = headwater_yaml::load(source).expect("the fixture loads");
        let written = render(loaded.value.as_map().expect("a mapping"));
        let again =
            headwater_yaml::load(&written).unwrap_or_else(|errors| panic!("{written}\n{errors:?}"));
        assert!(
            same(&loaded.value, &again.value),
            "{source}\nbecame\n{written}"
        );
    }

    #[test]
    fn a_taxonomy_of_every_shape_survives_a_round_trip() {
        round_trip(
            "\
taxonomy: acme
version: 1.0.0
vocabularies:
  lifecycle_state:
    - {value: draft, role: initial}
    - {value: current, role: live}
facets:
  status: {role: state, required: true}
regimes:
  voice:
    narrative: {}
  language:
    default: {tag: en-US, controlled: none}
shelves:
  decisions: {path: \"docs/decisions/**\", homogeneous: true}
identifier_schemes:
  decision_id: {pattern: \"{namespace}-DR-{seq:04d}\", namespace: repo, allocation: minted-once}
core:
  requires:
    - facet_role: state
    - relation_family: succession
      lifecycle_sensitive: true
",
        );
    }

    #[test]
    fn a_value_the_yaml_resolver_would_have_typed_is_written_back_as_written() {
        round_trip("facets:\n  answer: {default: no, count: 013}\n");
    }

    #[test]
    fn a_multiline_string_survives_as_one_scalar() {
        round_trip("shelves:\n  a:\n    reason: >-\n      one line\n      and another\n");
    }

    #[test]
    fn an_empty_collection_keeps_its_form() {
        round_trip("regimes:\n  voice:\n    narrative: {}\nmappings: []\n");
    }

    /// The value under `here` of a one-key source, as [`value`] writes it.
    fn only(source: &str) -> String {
        let loaded = headwater_yaml::load(source).expect("the fixture loads");
        let map = loaded.value.as_map().expect("a mapping");
        let found = crate::merge::lookup(map, &["here".to_string()]).expect("the one key");
        value(&found.value)
    }

    /// Every shape that a list entry can have comes back the same from one line.
    #[test]
    fn a_value_in_flow_form_loads_back_to_the_same_value() {
        for source in [
            "plain",
            "\"a, b: {c} [d] # e\"",
            "\"\"",
            "~",
            "- {kind: agent_rules, harness: [codex, claude-code], output: \"{dir}/AGENTS.md\"}\n- x\n",
            "a:\n  b: {}\n  c: []\n  \"d, e\": [[1, 2], {f: g}]\n  h:\n",
            "text: |\n  one line\n  and \"another\"\n",
            "on: no\ncount: 013\n\"\": \"- x\"\n",
        ] {
            let loaded = headwater_yaml::load(source).expect("the fixture loads");
            let written = flow(&loaded.value);
            assert!(!written.contains('\n'), "{written}");
            let again = headwater_yaml::load(&written)
                .unwrap_or_else(|errors| panic!("{written}\n{errors:?}"));
            assert!(same(&loaded.value, &again.value), "{source}\nbecame\n{written}");
        }
    }

    #[test]
    fn one_value_is_written_with_no_key_and_no_trailing_newline() {
        assert_eq!(only("here: behavior\n"), "behavior");
        assert_eq!(only("here: \"a b\"\n"), "\"a b\"");
    }

    #[test]
    fn an_empty_collection_is_written_in_its_flow_form() {
        assert_eq!(only("here: {}\n"), "{}");
        assert_eq!(only("here: []\n"), "[]");
    }

    #[test]
    fn a_mapping_is_written_from_column_zero() {
        assert_eq!(
            only("here: {pattern: \"SPEC-{slug}\", namespace: HW}\n"),
            "pattern: \"SPEC-{slug}\"\nnamespace: HW"
        );
    }

    #[test]
    fn a_sequence_is_written_from_column_zero() {
        assert_eq!(
            only("here:\n  - draft\n  - current\n"),
            "- draft\n- current"
        );
        assert_eq!(
            only("here:\n  - {value: draft, role: initial}\n"),
            "- value: draft\n  role: initial"
        );
    }
}
