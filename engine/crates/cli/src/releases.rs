// SPDX-License-Identifier: Apache-2.0
//! `headwater releases`: which versions a release index lists, with the
//! location and the digest of each one.
//!
//! [The contract](../../../../docs/interfaces/headwater-releases.md) states
//! the index format and every refusal below, and
//! [HW-DR-0187](../../../../docs/decisions/0187-a-second-verb-may-read-a-location-and-the-release-index-is-the-one-thing-it-reads.md)
//! rules that this verb may read the index from a location.
//!
//! Three properties are what a caller relies on:
//!
//! - **A location is never answered without its digest.** One entry of the
//!   stream that lacks a digest, or states one of the wrong shape, refuses the
//!   whole stream. The check runs before the range filter, so a defect in an
//!   entry the range leaves out still refuses.
//! - **A range has the one reading this engine has.** The filter is
//!   [`headwater_resolve::release::satisfies`], and the order is
//!   [`Version::precedence`]. Neither is written again here.
//! - **The verb checks no bytes.** It states what the index states. The verb
//!   that fetches the bytes checks them against the digest, and
//!   `tests/releases.rs` holds a tampered entry that this verb prints and
//!   `taxonomy vendor` refuses.
//!
//! A refusal quotes text of the index, and the caller does not always control
//! the index. [`run`] is the one exit of every refusal, and it escapes each
//! character that a terminal obeys. No sentence below escapes for itself.
//!
//! The parse is here and the request is in `headwater-fetch`, which returns a
//! bounded body and knows nothing of the format. The reader of the document
//! is [`crate::strict_json`], which reads JSON as RFC 8259 writes it. The YAML
//! loader that reads a harness payload is not that reader: it refuses some
//! JSON and reads some text that is not JSON.

use crate::strict_json::{self, get, Value};
use crate::vendor_argument::shown;
use headwater_resolve::release::{self, Version};
use headwater_yaml::json::Json;

/// The members of one JSON object.
type Members = [(String, Value)];

/// The format version of the index that this engine reads.
pub const FORMAT: i64 = 1;

/// The location that a run with no `--index` reads. A released engine keeps
/// the address it was built with, so the site must continue to answer here.
pub const LOCATION: &str = "https://headwater.tools/releases.json";

/// The operands and flags of `headwater releases`.
#[derive(clap::Args, Debug)]
pub struct ReleasesArgs {
    #[arg(
        value_name = "package",
        help = "the name of one package, as the index writes it. Without it the answer is the \
                releases of the engine"
    )]
    pub package: Option<String>,
    #[arg(
        long,
        value_name = "range",
        help = "keep only the versions that satisfy this requirement range, such as \
                `>=0.17 <0.18`. A pre-release satisfies only a range that names one"
    )]
    pub range: Option<String>,
    #[arg(
        long,
        value_name = "path-or-location",
        help = "the release index to read: a file, or an https:// location. Without it the verb \
                reads https://headwater.tools/releases.json. The fetch is bounded in size and in \
                time and carries no credential"
    )]
    pub index: Option<String>,
}

/// Why a run printed no answer. The sentence is the whole of it.
#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Another command line gets past it: a flag does not read, or this binary
    /// takes no location.
    Grammar(String),
    /// A fact about the index or about the place it is read from.
    Fact(String),
}

impl Refusal {
    /// The refusal with no character that a terminal obeys, whatever text of
    /// the index or of the command line its sentence quotes.
    fn escaped(self) -> Self {
        match self {
            Self::Grammar(why) => Self::Grammar(escaped(&why)),
            Self::Fact(why) => Self::Fact(escaped(&why)),
        }
    }
}

/// `text` with each character that [`obeyed`] names written as its escape,
/// `\u{1b}` for the escape character. The cost is linear in `text`, because an
/// index can hold a version of megabytes.
pub(crate) fn escaped(text: &str) -> String {
    let mut printed = String::with_capacity(text.len());
    for character in text.chars() {
        if obeyed(character) {
            printed.extend(character.escape_unicode());
        } else {
            printed.push(character);
        }
    }
    printed
}

/// Whether a terminal obeys `character` and does not print it: a control, a
/// line or paragraph separator, or a bidirectional formatting character.
///
/// It is the set of `headwater_fetch::shown`, which escapes an address. It is
/// written again here because a build without the `fetch` feature does not link
/// that crate, and a unit test below holds the two sets equal. A second one
/// holds it equal to the sets of `headwater_paint::visible` and of the JSON
/// writer (#2442).
fn obeyed(character: char) -> bool {
    character.is_control()
        || matches!(
            character,
            '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}'
        )
}

/// One entry of a stream that passed every check of its shape.
struct Entry {
    text: String,
    version: Version,
    /// The members of the answer after `version`.
    rest: Vec<(String, Json)>,
}

/// Run the verb and give the outcome to the one of three printers that it is
/// for: the answer, a refusal of the command line, or a refusal of a fact.
///
/// The binary passes its own three, so that the arm in `main.rs` is one call
/// and the line ratchet of `tests/verbs.rs` holds.
pub fn told<T>(
    ask: &ReleasesArgs,
    answered: impl FnOnce(&str) -> T,
    grammar: impl FnOnce(&str) -> T,
    fact: impl FnOnce(&str) -> T,
) -> T {
    match run(ask) {
        Ok(answer) => answered(&answer),
        Err(Refusal::Grammar(why)) => grammar(&why),
        Err(Refusal::Fact(why)) => fact(&why),
    }
}

/// Run the verb: the JSON document for standard output, or the refusal, in
/// which no character is one that a terminal obeys.
///
/// # Errors
///
/// A [`Refusal`] for each exit 1 that the contract states.
pub fn run(ask: &ReleasesArgs) -> Result<String, Refusal> {
    read(ask).map_err(Refusal::escaped)
}

/// [`run`], with the text that a refusal quotes as it was written.
///
/// [`LOCATION`] stands in for an absent `--index` before anything is read, so
/// it has the bounds and the refusals of a location that the caller names. An
/// empty value is not an absent one.
fn read(ask: &ReleasesArgs) -> Result<String, Refusal> {
    let index = ask.index.as_deref().unwrap_or(LOCATION);
    let (bytes, source) = match fetched(index)? {
        Some(read) => read,
        None => {
            // A location is taken above, so this value is read as a path, and
            // an address with a mistyped scheme is not printed (#2719).
            let takes = "`--index` takes a path or an `https://` location";
            if let Some(why) = crate::vendor_argument::not_shown(index.as_ref(), takes) {
                return Err(Refusal::Fact(why));
            }
            let bytes = std::fs::read(index).map_err(|error| {
                Refusal::Fact(format!(
                    "the release index at `{index}` does not open: {error}"
                ))
            })?;
            (bytes, format!("`{index}`"))
        }
    };
    let text = String::from_utf8(bytes).map_err(|_| {
        Refusal::Fact(format!(
            "{source} is not UTF-8 text, so it is no release index"
        ))
    })?;
    answer(&text, &source, ask.package.as_deref(), ask.range.as_deref())
}

/// The body at a location, with the location as a message names it, or `None`
/// for a path.
#[cfg(feature = "fetch")]
fn fetched(index: &str) -> Result<Option<(Vec<u8>, String)>, Refusal> {
    if !headwater_fetch::is_location(index) {
        return Ok(None);
    }
    headwater_fetch::fetch_bytes(index)
        .map(|bytes| Some((bytes, headwater_fetch::shown(index))))
        .map_err(|error| Refusal::Fact(error.to_string()))
}

/// This binary was built without the `fetch` feature, so it reads a path alone.
#[cfg(not(feature = "fetch"))]
fn fetched(index: &str) -> Result<Option<(Vec<u8>, String)>, Refusal> {
    let scheme = index.split_once("://").map_or("", |(scheme, _)| scheme);
    if scheme.eq_ignore_ascii_case("https") || scheme.eq_ignore_ascii_case("http") {
        return Err(Refusal::Grammar(
            "this binary was built without the `fetch` feature, so it takes no location. Fetch \
             the release index by other means and pass the file: `headwater releases --index \
             <path>`"
                .to_string(),
        ));
    }
    Ok(None)
}

/// The answer for one stream of the index in `text`. `source` is the index as
/// a refusal names it. `package` is `None` for the engine stream.
///
/// # Errors
///
/// [`Refusal::Grammar`] for a range that does not read, and [`Refusal::Fact`]
/// for an index or a stream that the contract refuses.
pub fn answer(
    text: &str,
    source: &str,
    package: Option<&str>,
    range: Option<&str>,
) -> Result<String, Refusal> {
    if let Some(range) = range {
        release::readable(range).map_err(|why| {
            // The reason quotes parts of the range, so it goes with the range.
            let why = match shown(range) == range {
                true => format!(": {why}"),
                false => String::new(),
            };
            let range = shown(range);
            Refusal::Grammar(format!(
                "`--range {range}` does not read as a requirement range{why}"
            ))
        })?;
    }
    let mut entries = stream(text, source, package).map_err(Refusal::Fact)?;
    if let Some(range) = range {
        let mut kept = Vec::new();
        for entry in entries {
            if release::satisfies(range, &entry.text).map_err(Refusal::Fact)? {
                kept.push(entry);
            }
        }
        entries = kept;
    }
    // A stable sort: two builds of one version keep the order of the index.
    entries.sort_by(|a, b| b.version.precedence(&a.version));
    let mut members = vec![("format".to_string(), Json::Raw(FORMAT.to_string()))];
    if let Some(package) = package {
        members.push(("package".to_string(), Json::string(package)));
    }
    let releases = entries.into_iter().map(|entry| {
        let mut members = vec![("version".to_string(), Json::String(entry.text))];
        members.extend(entry.rest);
        Json::Object(members)
    });
    members.push(("releases".to_string(), Json::Array(releases.collect())));
    Ok(Json::Object(members).render_pretty())
}

/// Every entry of the stream that the caller asked for, in the order of the
/// index, or the sentence that refuses the stream.
fn stream(text: &str, source: &str, package: Option<&str>) -> Result<Vec<Entry>, String> {
    let document = strict_json::parse(text)
        .map_err(|why| format!("{source} is not JSON, so it is no release index: {why}"))?;
    let Some(top) = document.as_object() else {
        return Err(format!(
            "{source} is JSON and not a JSON object, so it is no release index"
        ));
    };
    let reads = format!("this engine reads format `{FORMAT}` of the release index");
    match get(top, "format") {
        None => return Err(format!("{source} states no `format`, and {reads}")),
        Some(Value::Number(written)) if *written == FORMAT.to_string() => {}
        Some(other) => {
            // A string keeps its quotes, so that `"1"` does not read as `1`.
            let stated = match other {
                Value::Number(text) => text.clone(),
                Value::String(text) => format!("\"{text}\""),
                Value::Bool(flag) => flag.to_string(),
                Value::Null => "null".to_string(),
                Value::Array(_) => "an array".to_string(),
                Value::Object(_) => "an object".to_string(),
            };
            return Err(format!("{source} states format `{stated}`, and {reads}"));
        }
    }
    let (label, listed) = match package {
        None => (
            "the engine stream".to_string(),
            get(top, "engine")
                .and_then(Value::as_array)
                .ok_or_else(|| {
                    format!("{source} holds no `engine` array, so it lists no engine release")
                })?,
        ),
        Some(name) => {
            let packages = get(top, "packages")
                .and_then(Value::as_object)
                .ok_or_else(|| {
                    format!("{source} holds no `packages` object, so it lists no package")
                })?;
            let Some(found) = get(packages, name) else {
                let names: Vec<String> = packages
                    .iter()
                    .map(|(listed, _)| format!("`{listed}`"))
                    .collect();
                return Err(format!(
                    "{source} lists no package `{}`. It lists {}",
                    shown(name),
                    match names.is_empty() {
                        true => "no package".to_string(),
                        false => names.join(", "),
                    }
                ));
            };
            (
                format!("`{name}`"),
                found.as_array().ok_or_else(|| {
                    format!("package `{name}` in {source} is not an array of releases")
                })?,
            )
        }
    };
    let mut entries: Vec<Entry> = Vec::new();
    // A set, and not a scan of `entries`: every step of this read costs time
    // linear in the index, because the index comes from a location.
    let mut seen: std::collections::HashSet<&str> = std::collections::HashSet::new();
    for (at, node) in listed.iter().enumerate() {
        let place = format!("entry {} of {label} in {source}", at + 1);
        let Some(map) = node.as_object() else {
            return Err(format!("{place} is not an object"));
        };
        let Some(text) = member(map, "version") else {
            return Err(format!("{place} states no `version`"));
        };
        let version = Version::read(text)
            .map_err(|why| format!("{place} states a version that does not read: {why}"))?;
        if !seen.insert(text) {
            return Err(format!(
                "{label} states version {text} twice in {source}, and one version names one digest"
            ));
        }
        let rest = match package {
            None => targets(map, &|| format!("the engine {text} in {source}"))?,
            Some(name) => artifact(map, &|| format!("`{name}` {text} in {source}"))?,
        };
        entries.push(Entry {
            text: text.to_string(),
            version,
            rest,
        });
    }
    Ok(entries)
}

/// The text of a member that is there, is a string and is not empty. A member
/// of any other kind is an absent member, as the contract states.
fn member<'a>(map: &'a Members, key: &str) -> Option<&'a str> {
    get(map, key)?.as_str().filter(|text| !text.is_empty())
}

/// Whether `text` is 64 hexadecimal digits in lower case.
fn hex64(text: &str) -> bool {
    text.len() == 64
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// The words that name one place in the index, for a refusal.
///
/// A place is written only when a refusal needs it. It holds the version of
/// its entry, and an entry with one version of 2 MiB and 20,000 targets took
/// 1.4 s when each target wrote its place before it was read (2026-12-23).
type Place<'a> = &'a dyn Fn() -> String;

/// The `location` and the digest member `key` of one object, or the sentence
/// that refuses it. `shaped` says whether a digest has the shape the contract
/// states, and `shape` names that shape.
fn located(
    map: &Members,
    place: Place,
    key: &str,
    shaped: fn(&str) -> bool,
    shape: &str,
) -> Result<Vec<(String, Json)>, String> {
    let Some(location) = member(map, "location") else {
        return Err(format!("{} states no `location`", place()));
    };
    let Some(digest) = member(map, key) else {
        return Err(format!(
            "{} states no `{key}`, and an entry with no digest is never answered",
            place()
        ));
    };
    if !shaped(digest) {
        return Err(format!(
            "{} states `{key}` as `{digest}`, which is not {shape}",
            place()
        ));
    }
    Ok(vec![
        ("location".to_string(), Json::string(location)),
        (key.to_string(), Json::string(digest)),
    ])
}

/// The members of a package entry after its version: the location of the zip
/// and the release digest that `taxonomy vendor --expect` takes.
fn artifact(map: &Members, place: Place) -> Result<Vec<(String, Json)>, String> {
    located(
        map,
        place,
        "digest",
        |digest| digest.strip_prefix("sha256:").is_some_and(hex64),
        "`sha256:` and 64 hexadecimal digits in lower case",
    )
}

/// The members of an engine entry after its version: one `targets` object,
/// with the location of each archive and the SHA-256 of its bytes.
fn targets(map: &Members, place: Place) -> Result<Vec<(String, Json)>, String> {
    let Some(stated) = get(map, "targets").and_then(Value::as_object) else {
        return Err(format!("{} states no `targets` object", place()));
    };
    let mut targets = Vec::new();
    for (name, target) in stated {
        let place = || format!("target `{name}` of {}", place());
        let Some(map) = target.as_object() else {
            return Err(format!("{} is not an object", place()));
        };
        let members = located(
            map,
            &place,
            "sha256",
            hex64,
            "64 hexadecimal digits in lower case",
        )?;
        targets.push((name.clone(), Json::Object(members)));
    }
    Ok(vec![("targets".to_string(), Json::Object(targets))])
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    /// The two sets of characters are one set. `shown` cuts an address at a `?`
    /// and a `#`, and prints nothing before an `@`, for a reason that is not
    /// this one, so those three are left out by name.
    #[cfg(feature = "fetch")]
    #[test]
    fn a_refusal_escapes_the_characters_that_a_shown_address_escapes() {
        let mut compared = 0;
        let mut differ = Vec::new();
        for character in (char::MIN..=char::MAX).filter(|c| !['?', '#', '@'].contains(c)) {
            let address = format!("https://h/{character}");
            compared += 1;
            if escaped(&address) != headwater_fetch::shown(&address) {
                differ.push(character);
            }
        }
        // Every scalar value but the three.
        assert_eq!(compared, 0x11_0000 - 0x800 - 3);
        assert!(differ.is_empty(), "{differ:?}");
    }

    /// The prose writer and the JSON writer escape the same set (#2442). JSON
    /// escapes four characters more: the two its string syntax reserves, and
    /// the two that the loader refuses raw.
    #[test]
    fn a_report_and_an_answer_escape_the_characters_that_a_refusal_escapes() {
        let mut compared = 0;
        let mut prose = Vec::new();
        let mut json = Vec::new();
        for character in char::MIN..=char::MAX {
            // Inside a longer value, so that the rule for `::` does not act.
            let value = format!("a{character}b");
            compared += 1;
            if (headwater_check::paint::visible(&value) != value) != obeyed(character) {
                prose.push(character);
            }
            let more = matches!(character, '"' | '\\' | '\u{fffe}' | '\u{ffff}');
            let raw = Json::string(value.as_str()).render() == format!("\"{value}\"");
            if raw == (obeyed(character) || more) {
                json.push(character);
            }
        }
        // Every scalar value.
        assert_eq!(compared, 0x11_0000 - 0x800);
        assert!(prose.is_empty(), "{prose:?}");
        assert!(json.is_empty(), "{json:?}");
    }

    #[test]
    fn a_digest_is_sixty_four_lower_case_hexadecimal_digits_and_nothing_else() {
        assert!(hex64(A));
        assert!(hex64(&format!("{}0123456789abcdef", &A[16..])));
        assert!(!hex64(&A[1..]));
        assert!(!hex64(&format!("{A}a")));
        assert!(!hex64(&format!("{}g", &A[1..])));
        assert!(!hex64(&format!("{}A", &A[1..])));
        assert!(!hex64(&format!("{}`", &A[1..])));
        assert!(!hex64(&format!("{}/", &A[1..])));
        assert!(!hex64(&format!("{}:", &A[1..])));
    }

    #[test]
    fn a_null_or_an_empty_member_is_an_absent_member() {
        let index = |digest: &str| {
            format!(
                "{{\"format\": 1, \"packages\": {{\"p\": [{{\"version\": \"1.0.0\", \
                 \"location\": \"https://example.invalid/p.zip\", \"digest\": {digest}}}]}}}}"
            )
        };
        for absent in ["null", "\"\"", "[]", "{}", "5", "true"] {
            let refused = answer(&index(absent), "the index", Some("p"), None);
            let Err(Refusal::Fact(why)) = refused else {
                panic!("a digest of {absent} was answered: {refused:?}");
            };
            assert!(why.contains("states no `digest`"), "{why}");
        }
        assert!(answer(
            &index(&format!("\"sha256:{A}\"")),
            "the index",
            Some("p"),
            None
        )
        .is_ok());
    }

    /// The cost of an entry is linear in its targets, whatever the length of
    /// its version. With the place of each target written before the target
    /// was read, this entry copies its version of 4 MiB 80,000 times.
    #[test]
    fn an_entry_with_a_long_version_and_many_targets_reads_in_seconds() {
        let version = format!("1.0.0-{}", vec!["a"; 2 * 1024 * 1024].join("."));
        let targets: Vec<String> = (0..80_000)
            .map(|n| format!("\"t{n}\":{{\"location\":\"x\",\"sha256\":\"{A}\"}}"))
            .collect();
        let text = format!(
            "{{\"format\":1,\"engine\":[{{\"version\":\"{version}\",\"targets\":{{{}}}}}]}}",
            targets.join(",")
        );
        let began = std::time::Instant::now();
        let answered = answer(&text, "the index", None, None).expect("the entry reads");
        let spent = began.elapsed();
        assert_eq!(answered.matches("\"sha256\": ").count(), 80_000);
        // 0.3 s as written and 49 s with the early place, in the test build.
        assert!(spent.as_secs() < 10, "80,000 targets took {spent:?}");
    }

    /// The cost of a stream is linear in its entries. With a scan of the
    /// earlier entries for each new one, a stream of this size inside the
    /// 4 MiB that a fetch returns held the verb for 27 s of CPU (the verifier
    /// of #1607, 2026-12-23), and the time bounds of the fetch do not cover
    /// the read of the body. A file has no size bound, and 120,000 entries
    /// took 25 s in the test build with the scan, which is too near the bound
    /// below. This stream is twice that count and more.
    #[test]
    fn a_stream_of_two_hundred_and_fifty_thousand_entries_reads_in_seconds() {
        let entries: Vec<String> = (0..250_000)
            .map(|n| {
                format!(
                    "{{\"version\":\"{}.{}.{}\",\"targets\":{{\"t\":{{\"location\":\"x\",\"sha256\":\"{A}\"}}}}}}",
                    n / 10_000,
                    n / 100 % 100,
                    n % 100
                )
            })
            .collect();
        let text = format!("{{\"format\":1,\"engine\":[{}]}}", entries.join(","));
        let began = std::time::Instant::now();
        let answered = answer(&text, "the index", None, None).expect("the stream reads");
        let spent = began.elapsed();
        assert_eq!(answered.matches("\"version\": ").count(), 250_000);
        assert!(spent.as_secs() < 30, "250,000 entries took {spent:?}");
    }

    #[test]
    fn a_range_that_does_not_read_is_grammar_and_is_refused_before_the_index_is_read() {
        let refused = answer("not an index", "the index", None, Some(">=1 ~banana"));
        assert!(
            matches!(&refused, Err(Refusal::Grammar(why)) if why.contains("`--range >=1 ~banana`")),
            "{refused:?}"
        );
    }
}
