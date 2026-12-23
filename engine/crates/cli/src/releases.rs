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
//! - **An entry is never answered without its digest.** One entry of the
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
//! The parse is here and the request is in `headwater-fetch`, which returns a
//! bounded body and knows nothing of the format.

use headwater_resolve::release::{self, Version};
use headwater_yaml::json::Json;
use headwater_yaml::{Mapping, Value};

/// The format version of the index that this engine reads.
pub const FORMAT: i64 = 1;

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
        help = "the release index to read: a file, or an https:// location. The fetch is bounded \
                in size and in time and carries no credential. No release publishes an index \
                yet, so this flag is required"
    )]
    pub index: Option<String>,
}

/// Why a run printed no answer. The sentence is the whole of it.
#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Another command line gets past it: a flag is absent or does not read.
    Grammar(String),
    /// A fact about the index or about the place it is read from.
    Fact(String),
}

/// One entry of a stream that passed every check of its shape.
struct Entry {
    text: String,
    version: Version,
    /// The members of the answer after `version`.
    rest: Vec<(String, Json)>,
}

/// Run the verb: the JSON document for standard output, or the refusal.
///
/// # Errors
///
/// A [`Refusal`] for each exit 1 that the contract states.
pub fn run(ask: &ReleasesArgs) -> Result<String, Refusal> {
    let Some(index) = ask.index.as_deref() else {
        return Err(Refusal::Grammar(
            "`releases` takes `--index <path-or-location>`, the release index to read. No \
             release publishes an index yet, so there is no default location"
                .to_string(),
        ));
    };
    let (bytes, source) = match fetched(index)? {
        Some(read) => read,
        None => {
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
            Refusal::Grammar(format!(
                "`--range {range}` does not read as a requirement range: {why}"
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
    let document = headwater_yaml::load(text).ok();
    let Some(top) = document.as_ref().and_then(|node| node.value.as_map()) else {
        return Err(format!(
            "{source} is not a JSON object, so it is no release index"
        ));
    };
    let reads = format!("this engine reads format `{FORMAT}` of the release index");
    match top.get("format").map(|node| &node.value) {
        None => return Err(format!("{source} states no `format`, and {reads}")),
        Some(Value::Scalar(scalar))
            if headwater_yaml::core_schema::as_int(scalar) == Some(FORMAT) => {}
        Some(other) => {
            let stated = other
                .as_scalar()
                .map_or(other.kind_name(), |scalar| scalar.text.as_str());
            return Err(format!("{source} states format `{stated}`, and {reads}"));
        }
    }
    let (label, listed) = match package {
        None => (
            "the engine stream".to_string(),
            top.get("engine")
                .and_then(|node| node.value.as_seq())
                .ok_or_else(|| {
                    format!("{source} holds no `engine` array, so it lists no engine release")
                })?,
        ),
        Some(name) => {
            let packages = top
                .get("packages")
                .and_then(|node| node.value.as_map())
                .ok_or_else(|| {
                    format!("{source} holds no `packages` object, so it lists no package")
                })?;
            let Some(found) = packages.get(name) else {
                let names: Vec<String> = packages
                    .iter()
                    .map(|entry| format!("`{}`", entry.key.value))
                    .collect();
                return Err(format!(
                    "{source} lists no package `{name}`. It lists {}",
                    match names.is_empty() {
                        true => "no package".to_string(),
                        false => names.join(", "),
                    }
                ));
            };
            (
                format!("`{name}`"),
                found.value.as_seq().ok_or_else(|| {
                    format!("package `{name}` in {source} is not an array of releases")
                })?,
            )
        }
    };
    let mut entries: Vec<Entry> = Vec::new();
    for (at, node) in listed.iter().enumerate() {
        let place = format!("entry {} of {label} in {source}", at + 1);
        let Some(map) = node.value.as_map() else {
            return Err(format!("{place} is not an object"));
        };
        let Some(text) = member(map, "version") else {
            return Err(format!("{place} states no `version`"));
        };
        let version = Version::read(text)
            .map_err(|why| format!("{place} states a version that does not read: {why}"))?;
        if entries.iter().any(|entry| entry.text == text) {
            return Err(format!(
                "{label} states version {text} twice in {source}, and one version names one digest"
            ));
        }
        let rest = match package {
            None => targets(map, &format!("the engine {text} in {source}"))?,
            Some(name) => artifact(map, &format!("`{name}` {text} in {source}"))?,
        };
        entries.push(Entry {
            text: text.to_string(),
            version,
            rest,
        });
    }
    Ok(entries)
}

/// The text of a scalar member that is there and is not null or empty.
fn member<'a>(map: &'a Mapping, key: &str) -> Option<&'a str> {
    let scalar = map.get(key)?.value.as_scalar()?;
    match headwater_yaml::core_schema::as_null(scalar) || scalar.text.is_empty() {
        true => None,
        false => Some(scalar.text.as_str()),
    }
}

/// Whether `text` is 64 hexadecimal digits in lower case.
fn hex64(text: &str) -> bool {
    text.len() == 64
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// The `location` and the digest member `key` of one object, or the sentence
/// that refuses it. `shaped` says whether a digest has the shape the contract
/// states, and `shape` names that shape.
fn located(
    map: &Mapping,
    place: &str,
    key: &str,
    shaped: fn(&str) -> bool,
    shape: &str,
) -> Result<Vec<(String, Json)>, String> {
    let Some(location) = member(map, "location") else {
        return Err(format!("{place} states no `location`"));
    };
    let Some(digest) = member(map, key) else {
        return Err(format!(
            "{place} states no `{key}`, and an entry with no digest is never answered"
        ));
    };
    if !shaped(digest) {
        return Err(format!(
            "{place} states `{key}` as `{digest}`, which is not {shape}"
        ));
    }
    Ok(vec![
        ("location".to_string(), Json::string(location)),
        (key.to_string(), Json::string(digest)),
    ])
}

/// The members of a package entry after its version: the location of the zip
/// and the release digest that `taxonomy vendor --expect` takes.
fn artifact(map: &Mapping, place: &str) -> Result<Vec<(String, Json)>, String> {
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
fn targets(map: &Mapping, place: &str) -> Result<Vec<(String, Json)>, String> {
    let Some(stated) = map.get("targets").and_then(|node| node.value.as_map()) else {
        return Err(format!("{place} states no `targets` object"));
    };
    let mut targets = Vec::new();
    for target in stated.iter() {
        let name = &target.key.value;
        let place = format!("target `{name}` of {place}");
        let Some(map) = target.value.value.as_map() else {
            return Err(format!("{place} is not an object"));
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
        for absent in ["null", "\"\"", "[]", "{}"] {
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

    #[test]
    fn a_range_that_does_not_read_is_grammar_and_is_refused_before_the_index_is_read() {
        let refused = answer("not an index", "the index", None, Some(">=1 ~banana"));
        assert!(
            matches!(&refused, Err(Refusal::Grammar(why)) if why.contains("`--range >=1 ~banana`")),
            "{refused:?}"
        );
    }
}
