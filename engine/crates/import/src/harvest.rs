// SPDX-License-Identifier: Apache-2.0
//! The pinned-export anchor resolver: a document identity that another
//! repository's committed export holds.
//!
//! [Distribution and federation](../../../../docs/spec/distribution-and-federation.md#the-tier-above-a-corpus-harvests-it)
//! says how a tier above a corpus reaches the corpora below it. It declares an
//! anchor kind, exactly one resolver owns that kind, and "that resolver reads
//! pinned corpus exports, in the way that the `code_path` resolver reads a
//! source tree". [The taxonomy model](../../../../docs/spec/taxonomy-model.md) names three classes of resolver: the source tree, a
//! committed snapshot, and a pinned corpus export. This module is the third
//! ([#1233](https://github.com/headwater-ai/headwater/issues/1233)).
//!
//! # One pattern, the third instance
//!
//! [Distribution and federation](../../../../docs/spec/distribution-and-federation.md) also says that "a taxonomy pin, a requirements snapshot pin, and a
//! source-export pin all work the same way". So this module copies
//! [`crate::anchors`] and adds no mechanism of its own:
//!
//! - The pin is declared in `.headwater/taxonomy.yml`, under
//!   `harvests.<name>`, with the same fields as `imports.<name>`: `at`,
//!   `digest`, `channel` and `resolver`. It is not in the lock. The lock is
//!   what `headwater taxonomy resolve` writes, and a pin is what a person
//!   writes down.
//! - The digest is checked before any document is read, and a file whose bytes
//!   are not the pinned bytes binds nothing.
//! - A pin that did not open still supplies its resolver, and that resolver
//!   refuses every string with a reason that names the pin. An absent resolver
//!   would make the finding say that the run does not have a resolver it was
//!   declared to have, and send the reader to look for a missing feature
//!   instead of a missing file.
//! - An identity is looked up and never normalized. The whole normalization is
//!   [`str::trim`], because the publishing corpus owns the identity of its
//!   documents.
//!
//! # A missing export is never a narrower answer
//!
//! [Distribution and federation](../../../../docs/spec/distribution-and-federation.md): "a pinned export that the tier cannot read is a **finding that
//! names the pin**. It is never a narrower answer, delivered quietly." Each pin
//! supplies its own resolver, named in its own declaration, and each anchor
//! kind names one resolver. So an anchor into one repository is looked up in
//! that repository's export and nowhere else, and a second export that happens
//! to hold the same identifier cannot answer for the first. The fixture in
//! `engine/crates/cli/tests/harvest.rs` holds that.
//!
//! # The digest is over the one file
//!
//! An export is one file that `headwater export` writes, and it carries no
//! release record. So the pinned digest is [`headwater_hash::digest`] of the
//! bytes of that file, in the `sha256:<hex>` form every artifact of this engine
//! writes. `headwater export` prints it as `digest sha256:<hex>` (#1310): under
//! each declared export it leaves on disk, and on standard error after the
//! census when it writes to standard output. So the publisher copies the pin
//! from the run that wrote the file, and the tier can still check it with any
//! SHA-256 tool.
//!
//! # A withheld document, and a typo
//!
//! A filtered export can withhold a document, and [distribution and federation](../../../../docs/spec/distribution-and-federation.md) says that an anchor
//! into a withheld document resolves to `withheld` rather than to a dangling
//! reference. [HW-DR-0100](../../../../docs/decisions/0100-a-counted-tombstone-lists-a-digest-of-each-withheld-identifier-and-a-sealed-one-lists-nothing.md)
//! states what the export says for this. Under the `counted` grain each
//! tombstone lists the digest of each identifier it withheld, so a string that
//! the plain list does not hold is digested and tested against those lists. A
//! hit is [`headwater_graph::anchors::Binding::Withheld`], under the export's
//! profile, and this resolver is its one producer. A miss stays unresolved, and
//! the reason names the case: the export is not filtered, the string is not a
//! withheld identifier, the grain is `sealed` and the export lists nothing, or
//! the export predates the list. An export whose `export_version` states a
//! major above [`EXPORT_MAJOR`] is not read at all, because [the export
//! interface](../../../../docs/interfaces/headwater-export.md) says a reader
//! stops on a major it does not understand: its pin is unread, and every anchor
//! into it stays unresolved with the reason that names both majors.
//!
//! # The schemes an export states
//!
//! From export version 1.4 an export states every identifier scheme of the
//! corpus that published it, as `identifier_schemes` (#2221). The reader keeps
//! them for two uses. `headwater check` compares them with the schemes of the
//! tier, of every other pin and of every live sibling, and a pair that can
//! spell one identifier is `corpus.identifier.clash`. And a string that a
//! scheme of the export spells and the export does not hold is this export's
//! miss, so no other source of the same relation binds it. An export that
//! states no schemes still reads and still binds, and the check reports it as
//! `harvest.pin.schemes_unstated`, because nothing compared it.
//!
//! # No socket
//!
//! [`open`] takes a path under the repository root. Nothing here fetches, and a
//! scheduled job outside this engine is what commits a new copy.
//!
//! # The live form
//!
//! [HW-DR-0127](../../../../docs/decisions/0127-a-harvests-entry-reads-a-corpus-in-the-same-repository-live-and-every-corpus-in-a-repository-is-checked-for-an-identifier-clash.md)
//! decides a second form of an entry, for a corpus in the same repository. It
//! names the corpus root from the git top level as `corpus`, and one export
//! that the corpus declares as `export`, and it carries no `at`, `digest` or
//! `channel`. [`entries`] parses both forms, and refuses an entry that mixes
//! them by name. This crate does not read a live entry: loading a sibling
//! corpus takes `headwater-api`, which depends on this crate, so the reader is
//! `headwater_api::live`. What this module gives it is the declaration, as a
//! [`Live`], and [`carried`], which reads the identities out of the export
//! that reader derives through the one parser a pinned export goes through.

use headwater_graph::anchors::{Binding, Resolver};
use std::path::Path;

/// One pinned export, as `.headwater/taxonomy.yml` declares it under
/// `harvests.<name>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pin {
    /// The name the declaration is keyed by: which source corpus this is.
    pub name: String,
    /// Where the committed export sits, relative to the repository root.
    pub at: String,
    /// The digest of the export file, as the publisher stated it.
    pub digest: Option<String>,
    /// How the digest reached this repository, in the words of the person who
    /// wrote it down.
    pub channel: Option<String>,
    /// The anchor resolver this export supplies, by the name the taxonomy's
    /// `anchors` block gives it.
    pub resolver: String,
}

impl Pin {
    /// The pin as a finding names it: its name, its path and its digest.
    fn named(&self) -> String {
        format!(
            "the pinned export `{}` at `{}` ({})",
            self.name,
            self.at,
            self.digest.as_deref().unwrap_or("no digest")
        )
    }
}

/// One live entry, as `.headwater/taxonomy.yml` declares it under
/// `harvests.<name>`: a corpus in the same repository, read from the tree
/// (HW-DR-0127).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Live {
    /// The name the declaration is keyed by: which source corpus this is.
    pub name: String,
    /// The root of the sibling corpus, as a path from the git top level.
    pub corpus: String,
    /// The export of the sibling this entry reads, by the name its taxonomy
    /// declares the profile under, which is the name `headwater export
    /// --profile` takes.
    pub export: String,
    /// The anchor resolver this entry supplies, by the name the taxonomy's
    /// `anchors` block gives it.
    pub resolver: String,
}

/// Every entry of the `harvests` block, each in the form it declares.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Entries {
    /// The pinned exports, in declaration order.
    pub pins: Vec<Pin>,
    /// The live entries, in declaration order.
    pub live: Vec<Live>,
}

/// A resolver over the documents of one committed export.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Export {
    /// The name an anchor kind names it by.
    resolver: String,
    /// The pin, as a message names it.
    named: String,
    /// The digest of the bytes read. It is the revision of every binding, so a
    /// cached verdict about an edge moves when the harvest moves.
    digest: String,
    /// Every document identity the export holds, verbatim.
    ids: Vec<String>,
    /// Whether the export declares that a filter acted on it.
    filtered: bool,
    /// What the export says about what its filter withheld.
    withheld: Withheld,
    /// The identifier schemes the export states, and `None` where it states
    /// none: an export below version 1.4, one that leaves the member out, and
    /// one that did not read.
    schemes: Option<Vec<headwater_check::corpora::Scheme>>,
    /// Why this resolver holds no documents. Every string is refused with it.
    unavailable: Option<String>,
}

impl Export {
    /// A resolver that binds nothing and says why.
    pub fn unavailable(pin: &Pin, why: String) -> Self {
        Export {
            resolver: pin.resolver.clone(),
            named: pin.named(),
            digest: String::new(),
            ids: Vec::new(),
            filtered: false,
            withheld: Withheld::default(),
            schemes: None,
            unavailable: Some(why),
        }
    }

    /// The identifier schemes the export states, and `None` where it states
    /// none or did not read.
    pub fn schemes(&self) -> Option<&[headwater_check::corpora::Scheme]> {
        self.schemes.as_deref()
    }

    /// How many document identities this resolver can bind.
    pub fn held(&self) -> usize {
        self.ids.len()
    }

    /// Why this resolver binds nothing, and `None` where the export read.
    pub fn unread(&self) -> Option<&str> {
        self.unavailable.as_deref()
    }
}

impl Resolver for Export {
    fn name(&self) -> &str {
        &self.resolver
    }

    fn spells(&self, raw: &str) -> bool {
        let id = raw.trim();
        self.schemes.as_deref().is_some_and(|schemes| {
            headwater_check::corpora::templates(schemes)
                .iter()
                .any(|(_, template)| template.admits(id))
        })
    }

    fn resolve(&self, raw: &str) -> Binding {
        if let Some(why) = &self.unavailable {
            return Binding::Unresolved(why.clone());
        }
        let id = raw.trim();
        if id.is_empty() {
            return Binding::Unresolved("an empty anchor names nothing".to_string());
        }
        if self.ids.iter().any(|held| held == id) {
            return Binding::Resolved {
                matched: vec![id.to_string()],
                normalized: id.to_string(),
                excluded_by: None,
                revision: Some(self.digest.clone()).into(),
            };
        }
        if !self.filtered {
            return Binding::Unresolved(format!("{} holds no document `{id}`", self.named));
        }
        let named = &self.named;
        let profile = &self.withheld.profile;
        match &self.withheld.digests {
            Some(digests) if digests.contains(&headwater_hash::digest(id.as_bytes())) => {
                Binding::Withheld {
                    profile: profile.clone(),
                }
            }
            Some(_) => Binding::Unresolved(format!(
                "{named} holds no document `{id}`, and `{id}` is not one of the identifiers it \
                 withheld under the profile `{profile}`"
            )),
            None if self.withheld.grain.as_deref() == Some("sealed") => {
                Binding::Unresolved(format!(
                    "{named} holds no document `{id}`. The export is filtered under the `sealed` \
                     grain, where the existence of a withheld document is the secret, so it lists \
                     nothing and this run cannot tell a withheld document from a typo"
                ))
            }
            None => Binding::Unresolved(format!(
                "{named} holds no document `{id}`. The export is filtered, and it predates the \
                 digest of each withheld identifier in its tombstones (export version 1.3), so \
                 this run cannot tell a withheld document from a typo"
            )),
        }
    }
}

/// What a filtered export says about the documents its filter withheld.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Withheld {
    /// The name of the profile, `profile.name`. A withheld binding names it.
    profile: String,
    /// The grain, `profile.tombstone`, where the export states one.
    grain: Option<String>,
    /// The digest of every withheld identifier, over every tombstone. `None`
    /// where the export states no list: a `sealed` export, and a `counted` one
    /// older than export version 1.3. A 1.3 `counted` export that withheld
    /// nothing writes no tombstone, and its list is empty rather than absent.
    digests: Option<Vec<String>>,
}

/// Read the committed export one pin names, and build its resolver.
///
/// Every failure is an [`Export::unavailable`] rather than an error, because
/// the caller is a graph build that has a corpus to report on either way.
pub fn open(root: &Path, pin: &Pin) -> Export {
    let Some(pinned) = pin.digest.as_deref() else {
        return Export::unavailable(
            pin,
            format!(
                "nothing pins {}, so no document in it is a pinned identity. Write the digest \
                 the publisher gave you as `harvests.{}.digest` in `.headwater/taxonomy.yml`",
                pin.named(),
                pin.name
            ),
        );
    };
    let bytes = match std::fs::read(root.join(&pin.at)) {
        Ok(bytes) => bytes,
        Err(error) => {
            return Export::unavailable(pin, format!("{} did not read: {error}", pin.named()));
        }
    };
    let actual = headwater_hash::digest(&bytes);
    if actual != pinned {
        return Export::unavailable(
            pin,
            format!(
                "{} is not the pinned artifact: its bytes digest to {actual}",
                pin.named()
            ),
        );
    }
    match documents(&bytes) {
        Ok(Read {
            ids,
            filtered,
            withheld,
            schemes,
        }) => Export {
            resolver: pin.resolver.clone(),
            named: pin.named(),
            digest: actual,
            ids,
            filtered,
            withheld,
            schemes,
            unavailable: None,
        },
        Err(why) => Export::unavailable(pin, format!("{} did not read: {why}", pin.named())),
    }
}

/// What one parse of a native export gives.
struct Read {
    ids: Vec<String>,
    filtered: bool,
    withheld: Withheld,
    schemes: Option<Vec<headwater_check::corpora::Scheme>>,
}

/// Every document identity a native export holds, whether it declares a
/// filter, what it says about what the filter withheld, and the identifier
/// schemes it states.
fn documents(bytes: &[u8]) -> Result<Read, String> {
    let text = std::str::from_utf8(bytes).map_err(|_| "it is not UTF-8".to_string())?;
    let root =
        headwater_yaml::load(text).map_err(|errors| headwater_yaml::error::render(&errors))?;
    let map = root
        .value
        .as_map()
        .ok_or_else(|| "it is not a native export: the top level is not an object".to_string())?;
    // One parse of `export_version` makes both the refusal of a higher major
    // and the test for the identifier list (HW-DR-0100).
    let stated = map
        .get("export_version")
        .and_then(|version| version.value.as_scalar())
        .map(|version| version.text.trim().to_string());
    let version = stated.as_deref().and_then(major_minor);
    if let (Some(text), Some((major, _))) =
        (&stated, version.filter(|(major, _)| *major > EXPORT_MAJOR))
    {
        return Err(format!(
            "it states export version `{text}`, and its major {major} is above the major \
             {EXPORT_MAJOR} this engine reads, so its shape is not one this engine knows"
        ));
    }
    let declaration = map
        .get("profile")
        .and_then(|profile| profile.value.as_map());
    let member = |key: &str| {
        declaration
            .and_then(|profile| profile.get(key))
            .and_then(|node| node.value.as_scalar())
    };
    let filtered = member("filtered")
        .and_then(headwater_yaml::core_schema::as_bool)
        .unwrap_or(false);
    let mut digests: Option<Vec<String>> = None;
    for stone in map
        .get("tombstones")
        .and_then(|stones| stones.value.as_seq())
        .into_iter()
        .flatten()
        .filter_map(|stone| stone.value.as_map())
    {
        if let Some(listed) = stone
            .get("identifiers")
            .and_then(|identifiers| identifiers.value.as_seq())
        {
            digests.get_or_insert_with(Vec::new).extend(
                listed
                    .iter()
                    .filter_map(|digest| digest.value.as_scalar())
                    .map(|digest| digest.text.clone()),
            );
        }
    }
    let grain = member("tombstone").map(|grain| grain.text.clone());
    // A `counted` export from 1.3 on states every withheld identifier it holds,
    // so one with no tombstone withheld nothing, and a miss there is not
    // withheld. The list is then empty and not absent (HW-DR-0100).
    let lists = version.is_some_and(lists_identifiers);
    if lists && grain.as_deref() == Some("counted") {
        digests.get_or_insert_with(Vec::new);
    }
    let withheld = Withheld {
        profile: member("name")
            .map(|name| name.text.clone())
            .unwrap_or_default(),
        grain,
        digests,
    };
    let documents = map
        .get("graph")
        .and_then(|graph| graph.value.as_map())
        .and_then(|graph| graph.get("documents"))
        .and_then(|documents| documents.value.as_seq())
        .ok_or_else(|| {
            "it is not a native export: it holds no `graph.documents` list".to_string()
        })?;
    let ids = documents
        .iter()
        .filter_map(|document| document.value.as_map())
        .filter_map(|document| document.get("id"))
        .filter_map(|id| id.value.as_scalar())
        .map(|id| id.text.clone())
        .collect();
    // The schemes, from 1.4 on (#2221). A scheme is kept as the export
    // states it, and one whose pattern does not read admits nothing.
    let schemes = version
        .is_some_and(states_schemes)
        .then(|| {
            map.get("identifier_schemes")
                .and_then(|schemes| schemes.value.as_seq())
        })
        .flatten()
        .map(|schemes| {
            schemes
                .iter()
                .filter_map(|scheme| scheme.value.as_map())
                .map(|scheme| {
                    let text = |key: &str| {
                        scheme
                            .get(key)
                            .and_then(|node| node.value.as_scalar())
                            .map(|scalar| scalar.text.clone())
                            .unwrap_or_default()
                    };
                    headwater_check::corpora::Scheme {
                        name: text("name"),
                        pattern: text("pattern"),
                        namespace: text("namespace"),
                    }
                })
                .collect()
        });
    Ok(Read {
        ids,
        filtered,
        withheld,
        schemes,
    })
}

/// The digest of the bytes of a native export, and every document identity
/// they carry, verbatim.
///
/// The live reader derives an export in process and asks this what it holds,
/// so a derived export and a pinned one are read by the one parser, digested
/// the one way, and the refusal of a higher major covers both.
pub fn carried(bytes: &[u8]) -> Result<(String, Vec<String>), String> {
    documents(bytes).map(|read| (headwater_hash::digest(bytes), read.ids))
}

/// The major `export_version` this resolver understands. [The export
/// interface](../../../../docs/interfaces/headwater-export.md) says that a
/// reader that meets a higher major stops with a message, so an export above it
/// is an unread pin. It is the major of `headwater_generate::export::VERSION`,
/// which this crate cannot name, and a case in `cli/tests/harvest.rs` holds the
/// two equal.
pub const EXPORT_MAJOR: u64 = 1;

/// The major and the minor of an `export_version`, or nothing when it does not
/// read as `<major>.<minor>`.
fn major_minor(version: &str) -> Option<(u64, u64)> {
    let mut parts = version.trim().splitn(3, '.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next()?.parse::<u64>().ok()?;
    Some((major, minor))
}

/// Whether an export of this `(major, minor)` lists the digest of each
/// withheld identifier in a `counted` tombstone: 1.3 and every later version
/// this resolver reads. A version that does not read as `<major>.<minor>`
/// lists nothing.
fn lists_identifiers((major, minor): (u64, u64)) -> bool {
    (major, minor) >= (1, 3)
}

/// Whether an export of this `(major, minor)` states the identifier schemes
/// of its corpus as `identifier_schemes`: 1.4 and every later version this
/// resolver reads (#2221).
fn states_schemes((major, minor): (u64, u64)) -> bool {
    (major, minor) >= (1, 4)
}

/// Every resolver this repository's pinned exports supply, in declaration
/// order.
pub fn over(root: &Path, pins: &[Pin]) -> Vec<Export> {
    pins.iter().map(|pin| open(root, pin)).collect()
}

/// What a run of the checks is told about each pin, beside the resolver
/// [`over`] built for it: its name, its path, the digest of the bytes there,
/// and why it binds nothing where it does not. `exports` is what [`over`]
/// returned for `pins`, in the same order. See [`headwater_check::harvest`].
pub fn readings(
    root: &Path,
    pins: &[Pin],
    exports: &[Export],
) -> Vec<headwater_check::harvest::Harvest> {
    pins.iter()
        .zip(exports)
        .map(|(pin, export)| headwater_check::harvest::Harvest {
            name: pin.name.clone(),
            at: pin.at.clone(),
            digest: std::fs::read(root.join(&pin.at))
                .ok()
                .map(|bytes| headwater_hash::digest(&bytes)),
            unread: export.unread().map(str::to_string),
            schemes: export.schemes().map(<[_]>::to_vec),
            live: None,
        })
        .collect()
}

/// Every pinned export this repository declares, in declaration order.
///
/// Read out of `harvests` in `.headwater/taxonomy.yml`, beside `imports`. A
/// pin with no `at` or no `resolver` is refused by name. An import with no
/// resolver can still write edges that a later declaration binds, but a pin
/// exists only to supply a resolver, so a pin without one is a mistake and not
/// a stage. A pin with no `digest` is read, and its resolver refuses every
/// string with a reason that says what to write.
pub fn declared(root: &Path) -> Result<Vec<Pin>, String> {
    entries(root).map(|entries| entries.pins)
}

/// Every entry this repository declares under `harvests`, pinned and live.
///
/// An entry is live where it names `corpus` or `export`, and pinned
/// otherwise. A live entry names both and a `resolver`, and it carries no
/// `at`, `digest` or `channel`: an entry that sets a field of each form is
/// refused by name, because nothing says which of the two answers it wants
/// (HW-DR-0127). Whether `corpus` stays under the git top level is not
/// decided here. That is a fact about the tree, and the reader reports it as
/// a finding that names the corpus.
pub fn entries(root: &Path) -> Result<Entries, String> {
    let path = root.join(headwater_resolve::package::CONSUMER);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Entries::default()),
        Err(error) => return Err(format!("{}: {error}", path.display())),
    };
    let loaded = headwater_yaml::load(&text)
        .map_err(|errors| headwater_yaml::error::render(&errors))
        .map_err(|why| format!("{}: {why}", path.display()))?;
    let Some(map) = loaded.value.as_map() else {
        return Err(format!("{} is not a mapping", path.display()));
    };
    let Some(harvests) = crate::block(map, "harvests", "a mapping of pinned exports by name")?
    else {
        return Ok(Entries::default());
    };

    let mut out = Entries::default();
    for entry in harvests {
        let name = entry.key.value.clone();
        let Some(block) = entry.value.value.as_map() else {
            return Err(format!(
                "`harvests.{name}` is {}, and a pinned export is a mapping",
                entry.value.value.kind_name()
            ));
        };
        let text_of = |key: &str| {
            block
                .get(key)
                .and_then(|node| node.value.as_scalar())
                .map(|scalar| scalar.text.trim().to_string())
                .filter(|text| !text.is_empty())
        };
        // The form is read from which keys the entry writes, and not from
        // which of them hold text, so an empty `corpus:` is a live entry with
        // a field missing and never a pinned one.
        let written = |keys: &[&'static str]| -> Vec<&'static str> {
            keys.iter()
                .copied()
                .filter(|key| block.get(key).is_some())
                .collect()
        };
        let live = written(&["corpus", "export"]);
        if !live.is_empty() {
            let pinned = written(&["at", "digest", "channel"]);
            if !pinned.is_empty() {
                let listed = |keys: &[&str]| {
                    keys.iter()
                        .map(|key| format!("`{key}`"))
                        .collect::<Vec<_>>()
                        .join(" and ")
                };
                return Err(format!(
                    "`harvests.{name}` sets {} and also {}. An entry is one form or the other: \
                     the live form names `corpus` and `export` and reads the corpus from the \
                     tree, and the pinned form names `at` and `digest` and reads a committed \
                     export. Remove the fields of one form",
                    listed(&live),
                    listed(&pinned)
                ));
            }
            let corpus = text_of("corpus").ok_or_else(|| {
                format!(
                    "`harvests.{name}` names an `export` and no `corpus`, so nothing says which \
                     corpus of this repository holds that export. Write the root of the corpus \
                     as `corpus`, as a path from the git top level"
                )
            })?;
            let export = text_of("export").ok_or_else(|| {
                format!(
                    "`harvests.{name}` names a `corpus` and no `export`, so nothing says which \
                     of its documents this repository may bind. Write the name of an export \
                     that the corpus declares as `export`"
                )
            })?;
            let resolver = text_of("resolver").ok_or_else(|| {
                format!(
                    "`harvests.{name}` names no `resolver`, so no anchor kind can reach the \
                     corpus it reads"
                )
            })?;
            out.live.push(Live {
                name,
                corpus,
                export,
                resolver,
            });
            continue;
        }
        let at = text_of("at").ok_or_else(|| {
            format!(
                "`harvests.{name}` names no `at`, so nothing says where the committed export is"
            )
        })?;
        // A resolver reads repository content and nothing else (the taxonomy model (docs/spec/taxonomy-model.md)), so a
        // path that leaves the repository root is refused rather than read.
        if !crate::contained(root, &at) {
            return Err(format!(
                "`harvests.{name}.at` is `{at}`, and a pinned export is read from a path under \
                 the repository root: write it relative, with no `..` segment and no symlink \
                 that leads out of the root"
            ));
        }
        let resolver = text_of("resolver").ok_or_else(|| {
            format!(
                "`harvests.{name}` names no `resolver`, so no anchor kind can reach the export it \
                 pins"
            )
        })?;
        out.pins.push(Pin {
            name,
            at,
            digest: text_of("digest"),
            channel: text_of("channel"),
            resolver,
        });
    }
    Ok(out)
}
