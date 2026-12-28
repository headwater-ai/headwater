// SPDX-License-Identifier: Apache-2.0
//! Splitting a register into one document per entry (#2281).
//!
//! An adopter's existing tree often keeps many entries in one file: a pipe
//! table with one requirement per row, or a file of headed sections with one
//! decision per heading. Every check of this engine reads a document, so an
//! entry inside a register is invisible to it. This module reads such a file
//! and plans one document per entry, of the kind the adopter names, placed
//! where `headwater new` would place it. It never edits the register.
//!
//! # What it decides, and what it borrows
//!
//! Each entry goes through [`crate::propose`], so the placement, the required
//! facets, their opening values and the required sections are the ones a
//! scaffold of the same kind and title would write. The split and `new`
//! therefore cannot disagree about where a document of a kind goes. What the
//! split adds is the identifier and the content:
//!
//! - **An identifier the scheme admits is kept** as the document's `id`.
//! - **An identifier the scheme does not admit is kept as a former
//!   identifier**, under the facet in the `former_identifier` role, and the
//!   document gets a minted one. `headwater explain <old>` then resolves to it.
//! - **An entry with no identifier is refused**, unless the adopter asked for
//!   minting. Then it gets the next value of the scheme.
//!
//! Every value this run mints comes from one reconcile: the highest value the
//! corpus, its former identifiers, the claim store and the kept identifiers of
//! this register already spend, and then the values after it in order. A loop
//! over [`crate::propose`] would mint the same value for every entry, because
//! the tree does not change between two calls. Every identifier the split
//! writes takes a claim under `.headwater/ids/` where its shelf takes one, so
//! that no other branch mints onto it (HW-DR-0054).
//!
//! # Refusal is by file and line, and the plan is whole or absent
//!
//! A row whose cells do not match the header, a row or heading with no
//! identifier where one is required, a block with no heading text, an
//! identifier that two entries carry, and a target that already holds other
//! bytes are each refused by `path:line`. Every refusal is collected before the
//! verb reports, so an adopter sees all of them in one run. A plan with any
//! refusal writes nothing.
//!
//! # A relative link is rewritten, or named
//!
//! A relative link counts from the directory of the file that holds it, and a
//! document stands in another directory than its register. So each entry is
//! read a second time from its own source with its links written for the
//! directory the document goes into (#2351), through
//! [`headwater_doc::relink`]. The file name and the identifier come from the
//! first reading, so no link moves either one. A link the split leaves is a
//! [`LeftLink`] of the plan: information, and never a refusal.
//!
//! # A second run writes nothing
//!
//! An entry whose identifier, kept or former, already resolves to a document of
//! the kind is already split, and so is a target that holds exactly the bytes
//! this run would write. A minted entry has no identifier to look up, so it is
//! already split when a document of the kind sits at a file name that ends in
//! the entry's slug. Such an entry is reported and not written.

use crate::tree::{create_all, Composed, Unmade};
use crate::{
    list, mint, one_shelf, place, placement, propose, slugify, Place, Refusal, Request, Sources,
};
use headwater_check::Date;
use headwater_doc::relink::{self, Links, Reach};
use headwater_meta::identifier::Template;
use std::ops::Range;

/// Which shape the register has, and how its parts map onto a document.
pub enum Shape<'a> {
    /// A pipe table, one entry per row.
    Table {
        /// The header of the identifier column, and nothing where the register
        /// carries none and every identifier is minted.
        id: Option<&'a str>,
        /// The header of the column that holds each entry's title.
        title: &'a str,
        /// `(column header, facet)`: the cell is the facet's value.
        fields: &'a [(String, String)],
        /// Column headers whose cell is body text under a heading of that name.
        sections: &'a [String],
    },
    /// Headed sections at one ATX level, one entry per heading.
    Blocks {
        /// The number of `#` characters a heading of an entry opens with.
        level: usize,
        /// Whether the first word of each heading is the entry's identifier.
        heading_id: bool,
    },
}

/// What a caller asks the split for.
pub struct Ask<'a> {
    /// The register, relative to the root, with `/` separators.
    pub file: &'a str,
    /// The register's bytes.
    pub text: &'a str,
    pub kind: &'a str,
    pub shape: Shape<'a>,
    /// Mint an identifier for an entry that carries none.
    pub mint: bool,
    pub now: Date,
    pub drafted_by: Option<&'a str>,
    /// The one directory every entry goes into, where the shelf leaves it
    /// open: `--directory`, with the meaning it has for `new` (#2495).
    pub directory: Option<&'a str>,
    /// The sites `corpus.sites` declares, whose rule says which anchors the
    /// headings of a new document give.
    pub sites: &'a [headwater_resolve::sites::Site],
}

impl Ask<'_> {
    /// Where each entry is placed: the caller's directory, and the slug of
    /// the entry's title as its file name.
    fn place(&self) -> Place<'_> {
        Place {
            shelf: None,
            directory: self.directory,
            file_name: None,
        }
    }
}

/// One entry this run cannot split, or a reason the whole register cannot be.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    pub path: String,
    /// The 1-based line of the register, and nothing for a refusal of the
    /// request as a whole.
    pub line: Option<usize>,
    pub why: String,
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.line {
            Some(line) => write!(f, "{}:{line}: {}", self.path, self.why),
            None => write!(f, "{}: {}", self.path, self.why),
        }
    }
}

/// What becomes of one entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fate {
    /// This run writes it.
    New,
    /// A document already stands for it, at this path, so this run writes
    /// nothing for it.
    Already(String),
}

/// A link of an entry that the document carries as the register writes it,
/// and that does not reach there what it reached in the register.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftLink {
    /// The line of the register the link opens on.
    pub line: usize,
    /// The link as the register writes it.
    pub link: String,
    pub why: &'static str,
}

/// One entry, planned.
#[derive(Clone, Debug)]
pub struct Planned {
    /// The line of the register the entry starts on.
    pub line: usize,
    pub path: String,
    /// The identifier the document carries, and nothing for a kind with no
    /// scheme.
    pub id: Option<String>,
    /// The identifier the register carried, where the document records it as a
    /// former identifier.
    pub former: Option<String>,
    pub minted: bool,
    /// The claim file this entry writes, and nothing where it writes none.
    pub claim: Option<String>,
    pub text: String,
    pub fate: Fate,
    /// The links the document carries as written, for a person to repair.
    /// Nothing for an entry whose identifier already names a document, because
    /// this run composes nothing for it.
    pub left: Vec<LeftLink>,
}

/// Every entry of a register, planned, with no refusal.
#[derive(Clone, Debug)]
pub struct Split {
    pub file: String,
    pub kind: String,
    pub entries: Vec<Planned>,
}

impl Split {
    /// The entries this run writes.
    pub fn pending(&self) -> usize {
        self.entries
            .iter()
            .filter(|entry| entry.fate == Fate::New)
            .count()
    }

    /// Every file this run creates: each claim, then each document, so that a
    /// claim stands before the document that spends it.
    pub fn to_create(&self) -> Vec<Composed> {
        let new = || self.entries.iter().filter(|entry| entry.fate == Fate::New);
        let claims = new().filter_map(|entry| {
            entry.claim.as_ref().map(|claim| Composed {
                path: claim.clone(),
                text: headwater_check::claim::contents_for(&entry.path),
            })
        });
        let documents = new().map(|entry| Composed {
            path: entry.path.clone(),
            text: entry.text.clone(),
        });
        claims.chain(documents).collect()
    }

    /// One line per entry, for a person to read before `--write`.
    pub fn render(&self) -> String {
        let mut out = format!(
            "{} entries of {} split into documents of the kind `{}`\n",
            self.entries.len(),
            self.file,
            self.kind
        );
        for entry in &self.entries {
            let id = entry.id.as_deref().unwrap_or("no identifier");
            let how = match (&entry.former, entry.minted) {
                (Some(former), _) => format!(", minted, with former identifier {former}"),
                (None, true) => ", minted".to_string(),
                (None, false) => String::new(),
            };
            match &entry.fate {
                Fate::New => out.push_str(&format!(
                    "  {}:{} -> {} ({id}{how})\n",
                    self.file, entry.line, entry.path
                )),
                Fate::Already(path) => out.push_str(&format!(
                    "  {}:{} -> {path} (already split, nothing to write)\n",
                    self.file, entry.line
                )),
            }
            for left in &entry.left {
                out.push_str(&format!(
                    "    {}:{}: {} is left as written: {}\n",
                    self.file, left.line, left.link, left.why
                ));
            }
        }
        out
    }
}

/// Write every file of the plan, or none.
pub fn write(root: &std::path::Path, split: &Split) -> Result<Vec<String>, Box<Unmade>> {
    create_all(root, split.to_create())
}

/// What a register entry holds, read off the source and not yet planned.
struct Entry {
    line: usize,
    id: Option<String>,
    title: String,
    fields: Vec<(String, String)>,
    body: Body,
    /// The bytes of the register the entry was read from: its row, or its
    /// heading line and its body.
    source: Range<usize>,
    /// The header row and the delimiter row above a table row, and an empty
    /// range for a headed section.
    header: Range<usize>,
}

enum Body {
    /// `(heading, text)`, from the table's mapped columns.
    Sections(Vec<(String, String)>),
    /// The block's own bytes after its heading line.
    Verbatim(String),
}

/// Plan the split, and write nothing.
pub fn plan(sources: &Sources<'_>, ask: &Ask<'_>) -> Result<Split, Vec<Refused>> {
    let refuse = |line: Option<usize>, why: String| Refused {
        path: ask.file.to_string(),
        line,
        why,
    };
    let entries = match &ask.shape {
        Shape::Table {
            id,
            title,
            fields,
            sections,
        } => read_table(ask.file, ask.text, *id, title, fields, sections)?,
        Shape::Blocks { level, heading_id } => {
            read_blocks(ask.file, ask.text, *level, *heading_id)?
        }
    };
    let mut refused = Vec::new();

    // `split` takes no `--shelf`, so it does not print the sentence that offers
    // one (#2349).
    let shelf = one_shelf(sources.shelves, ask.kind, None).map_err(|why| {
        let why = match &why {
            Refusal::KindOnManyShelves { kind, shelves } => format!(
                "`{kind}` sits on {}, and `headwater split` takes a kind with one shelf. \
                 `headwater new {kind} --shelf <name>` writes one document on the shelf it names",
                list(shelves)
            ),
            other => other.to_string(),
        };
        vec![refuse(None, why)]
    })?;
    let scheme = sources.shape.identifier_scheme_of(ask.kind);
    let template = match scheme {
        Some(scheme) => Some(
            Template::parse(&scheme.pattern, &scheme.namespace)
                .map_err(|why| vec![refuse(None, why.0)])?,
        ),
        None => None,
    };
    let carries_ids = entries.iter().any(|entry| entry.id.is_some());
    if scheme.is_none() && carries_ids {
        return Err(vec![refuse(
            None,
            format!(
                "the kind `{}` declares no identifier scheme, so an identifier the register \
                 carries has nowhere to go. Split it without one",
                ask.kind
            ),
        )]);
    }
    let former_facet = sources
        .shape
        .facet_in_role("former_identifier")
        .map(|facet| facet.name.clone());
    let mapped = mapped_fields(&ask.shape);
    for (at, (column, facet)) in mapped.iter().copied().enumerate() {
        // A facet holds one value, so a second mapping of it would write its
        // key twice, and no reader loads that document (#2385).
        if let Some((first, _)) = mapped[..at].iter().find(|(_, known)| *known == facet) {
            refused.push(refuse(
                None,
                format!(
                    "`--field {first}={facet}` and `--field {column}={facet}` both map to the \
                     facet `{facet}`, which holds one value. Map one column to it"
                ),
            ));
        }
        let declared = sources
            .shape
            .facets
            .iter()
            .any(|known| &known.name == facet);
        let reserved = ["id"]
            .iter()
            .map(|name| name.to_string())
            .chain(former_facet.clone())
            .chain(sources.shape.facet_in_role("name").map(|f| f.name.clone()))
            .any(|name| &name == facet);
        if !declared || reserved {
            refused.push(refuse(
                None,
                match reserved {
                    true => format!(
                        "a column cannot map to `{facet}`, which the split writes from the \
                         identifier or the title"
                    ),
                    false => format!(
                        "a column maps to `{facet}`, and this taxonomy declares no such facet"
                    ),
                },
            ));
        }
        // The directory of the run is in one corpus root, which gives the value
        // to every entry, as `new` refuses `--facet` for it (HW-DR-0207).
        let mut from_root = sources.shelves.root_facets.iter();
        if from_root.any(|root| &root.name == facet) {
            refused.push(refuse(
                None,
                format!(
                    "a column cannot map to `{facet}`, because the corpus root of the document \
                     gives its value. Leave the column out, and pick the root with `--directory`"
                ),
            ));
        }
    }

    // The identifiers the register keeps, and the first line that carries each,
    // so a second carrier is refused by its own line.
    let mut first: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    let mut kept_highest: Option<u64> = None;
    for entry in &entries {
        let Some(id) = entry.id.as_deref() else {
            if scheme.is_some() && !ask.mint {
                refused.push(refuse(
                    Some(entry.line),
                    "this entry carries no identifier, and the kind mints under a scheme. Give \
                     it one, or pass `--mint` to mint one"
                        .to_string(),
                ));
            }
            continue;
        };
        match first.get(id) {
            Some(earlier) => refused.push(refuse(
                Some(entry.line),
                format!("the identifier `{id}` is carried by line {earlier} too, so two documents would claim it"),
            )),
            None => {
                first.insert(id, entry.line);
            }
        }
        if let Some(sequence) = template
            .as_ref()
            .filter(|template| template.admits(id))
            .and_then(|template| template.sequence_of(id))
        {
            kept_highest = Some(kept_highest.map_or(sequence, |high| high.max(sequence)));
        }
    }

    // The links of the whole register, read once: a reference definition can
    // stand outside every entry.
    let register = Register::read(sources.root, ask);

    // One reconcile for every value this run mints.
    let mut next: Option<u64> = None;
    let mut planned = Vec::new();
    let mut paths: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for entry in &entries {
        let request = Request {
            kind: ask.kind,
            title: &entry.title,
            summary: None,
            now: ask.now,
            relates: &[],
            given: &[],
            place: ask.place(),
            drafted_by: ask.drafted_by,
        };
        let mut proposed = match propose(sources, &request) {
            Ok(proposed) => proposed,
            // A path that is taken is answered below, against this entry's own
            // identifier and bytes.
            Err(Refusal::PathTaken { .. }) | Err(Refusal::IdentifierTaken { .. }) => {
                match propose_untaken(sources, ask, &entry.title) {
                    Ok(proposed) => proposed,
                    Err(why) => {
                        refused.push(refuse(Some(entry.line), why));
                        continue;
                    }
                }
            }
            // `new` takes a bound folder from `--facet`, and this verb has no
            // such flag, so its refusal names the verb that does (#2358).
            Err(Refusal::FolderFacetNeeded { shelf, pattern, .. }) => {
                refused.push(refuse(
                    Some(entry.line),
                    format!(
                        "the shelf `{shelf}` declares `{pattern}`, which names one folder for \
                         each value of a facet, and `split` names no folder for an entry. Write \
                         each document with `headwater new --facet <facet>=<value>` instead"
                    ),
                ));
                continue;
            }
            Err(why) => {
                refused.push(refuse(Some(entry.line), why.to_string()));
                continue;
            }
        };
        let slug = slugify(&entry.title);

        // Already split: the identifier resolves, live or former.
        if let Some(node) = entry.id.as_deref().and_then(|id| sources.index.node(id)) {
            match node.kind.as_deref() == Some(ask.kind) {
                true => planned.push(already(entry, &node.path, node.id.clone())),
                false => refused.push(refuse(
                    Some(entry.line),
                    format!(
                        "the identifier `{}` is already carried by {}, which is not a `{}`",
                        entry.id.as_deref().unwrap_or_default(),
                        node.path,
                        ask.kind
                    ),
                )),
            }
            continue;
        }

        let keeps = match (entry.id.as_deref(), template.as_ref()) {
            (Some(id), Some(template)) => template.admits(id),
            _ => false,
        };
        let needs_mint = template.is_some() && !keeps;
        if needs_mint && entry.id.is_none() {
            // A minted entry is already split when a document of the kind sits
            // at a file name that ends in its slug.
            // With `--directory`, only a document in the directory this entry
            // goes into counts, so a split into a second one is not a re-run.
            let directory = ask
                .directory
                .map(|_| proposed.path.rsplit_once('/').map_or("", |(dir, _)| dir));
            if let Some(node) = sources.index.typed.iter().find(|node| {
                node.kind.as_deref() == Some(ask.kind)
                    && ends_in_slug(&node.path, &slug)
                    && directory.is_none_or(|directory| {
                        node.path.rsplit_once('/').map_or("", |(dir, _)| dir) == directory
                    })
            }) {
                planned.push(already(entry, &node.path, node.id.clone()));
                continue;
            }
        }

        let mut minting = proposed.minting.clone();
        if let (Some(minting), Some(template)) = (minting.as_mut(), template.as_ref()) {
            if keeps {
                let id = entry.id.clone().unwrap_or_default();
                minting.sequence = template.sequence_of(&id);
                minting.id = id;
            } else {
                let value = match next {
                    Some(value) => value,
                    None => {
                        let floor = mint(sources, ask.kind, &slug)
                            .ok()
                            .flatten()
                            .and_then(|minted| minted.sequence);
                        match (floor, kept_highest) {
                            (Some(floor), Some(kept)) => floor.max(kept + 1),
                            (Some(floor), None) => floor,
                            (None, Some(kept)) => kept + 1,
                            (None, None) => 1,
                        }
                    }
                };
                let id = match template.mint(Some(&slug), Some(value)) {
                    Ok(id) => id,
                    Err(why) => {
                        refused.push(refuse(Some(entry.line), why.0));
                        continue;
                    }
                };
                next = Some(value + 1);
                minting.sequence = template.sequence_of(&id).or(Some(value));
                minting.id = id;
            }
            minting.claim = scheme
                .filter(|scheme| headwater_check::claim::takes_a_claim(shelf, scheme))
                .map(|scheme| headwater_check::claim::path_of(&scheme.name, &minting.id));
        }

        let place_at = match placement(shelf, ask.place(), &[], sources.roots)
            .and_then(|at| place(&at, shelf, &proposed.fields, &[], &slug, minting.as_ref()))
        {
            Ok(path) => path,
            Err(why) => {
                refused.push(refuse(Some(entry.line), why.to_string()));
                continue;
            }
        };
        if let Some(earlier) = paths.get(&place_at) {
            refused.push(refuse(
                Some(entry.line),
                format!("this entry would be written to {place_at}, which line {earlier} is written to too"),
            ));
            continue;
        }
        paths.insert(place_at.clone(), entry.line);

        // A claim another document already holds is refused, and one this
        // document already holds is not written again.
        let mut claim = minting.as_ref().and_then(|m| m.claim.clone());
        if let (Some(m), Some(scheme)) = (minting.as_ref(), scheme) {
            match sources.claims.claimant(&scheme.name, &m.id) {
                Some(claimant) if claimant == place_at => claim = None,
                Some(claimant) => {
                    refused.push(refuse(
                        Some(entry.line),
                        format!("the identifier `{}` is already claimed by {claimant}", m.id),
                    ));
                    continue;
                }
                None => {}
            }
        }

        let former = match (needs_mint, &entry.id) {
            (true, Some(old)) => Some(old.clone()),
            _ => None,
        };
        if former.is_some() && former_facet.is_none() {
            refused.push(refuse(
                Some(entry.line),
                format!(
                    "the identifier `{}` does not match the scheme of `{}`, and this taxonomy \
                     declares no facet in the `former_identifier` role to keep it in",
                    entry.id.as_deref().unwrap_or_default(),
                    ask.kind
                ),
            ));
            continue;
        }
        proposed.minting = minting;
        proposed.path = place_at.clone();
        let (moved, left) = match register.moved(ask, entry, &place_at) {
            Ok(moved) => moved,
            Err(why) => {
                refused.push(refuse(Some(entry.line), why));
                continue;
            }
        };
        let entry = moved.as_ref().unwrap_or(entry);
        if moved.is_some() {
            name(sources, &mut proposed, &entry.title);
        }
        let text = compose(
            sources,
            ask,
            &proposed,
            entry,
            former.as_deref().zip(former_facet.as_deref()),
        );

        // A target already on the tree: the same bytes are already written,
        // and any other bytes are refused rather than overwritten.
        let fate = match std::fs::read(sources.root.join(&place_at)) {
            Ok(bytes) if bytes == text.as_bytes() => Fate::Already(place_at.clone()),
            Ok(_) => {
                refused.push(refuse(
                    Some(entry.line),
                    format!("{place_at} already holds other bytes, and the split never overwrites a file"),
                ));
                continue;
            }
            Err(_) => Fate::New,
        };
        let left = named(left, &text, ask.sites, &place_at);
        planned.push(Planned {
            line: entry.line,
            path: place_at,
            id: proposed.minting.as_ref().map(|m| m.id.clone()),
            former,
            minted: needs_mint,
            claim: match fate {
                Fate::New => claim,
                Fate::Already(_) => None,
            },
            text,
            fate,
            left,
        });
    }

    match refused.is_empty() {
        true => Ok(Split {
            file: ask.file.to_string(),
            kind: ask.kind.to_string(),
            entries: planned,
        }),
        false => Err(refused),
    }
}

fn already(entry: &Entry, path: &str, id: String) -> Planned {
    Planned {
        line: entry.line,
        path: path.to_string(),
        id: Some(id),
        former: None,
        minted: false,
        claim: None,
        text: String::new(),
        fate: Fate::Already(path.to_string()),
        left: Vec::new(),
    }
}

/// The register as its links read it.
struct Register {
    /// The path of the register from the root, and `None` where it stands
    /// outside the root.
    path: Option<String>,
    links: Links,
}

impl Register {
    fn read(root: &std::path::Path, ask: &Ask<'_>) -> Register {
        // The split reads a file whose front matter does not load, so its
        // links are read from the whole text then.
        let links = match headwater_doc::parse_prose(ask.text) {
            Ok(document) => Links::of_file(&document.body, ask.text),
            Err(_) => Links::of_file(&headwater_doc::body::scan(ask.text, ask.text, 0), ask.text),
        };
        Register {
            path: from_root(root, ask.file),
            links,
        }
    }

    /// `entry` with its links written for the document at `path`, or nothing
    /// where no link of it changes, and each link that stays as written and
    /// might not reach its target from there.
    fn moved(
        &self,
        ask: &Ask<'_>,
        entry: &Entry,
        path: &str,
    ) -> Result<(Option<Entry>, Vec<Unmoved>), String> {
        let links = self.links.part(ask.text, entry.source.clone());
        if links.is_empty() {
            return Ok((None, Vec::new()));
        }
        let source = &ask.text[entry.source.clone()];
        let table = matches!(ask.shape, Shape::Table { .. });
        let to = directory_of(path);
        let (text, mut left) = links.rewritten(source, table, |written| self.reach(written, to).0);
        left.sort_by_key(|link| link.at);
        let line = |at: usize| entry.line + source[..at].matches('\n').count();
        let mut left: Vec<Unmoved> = left
            .into_iter()
            .map(|link| {
                let destination = link.destination.as_deref().unwrap_or_default();
                Unmoved {
                    heading: destination.strip_prefix('#').map(str::to_string),
                    link: LeftLink {
                        line: line(link.at),
                        why: self
                            .reach(destination, to)
                            .1
                            .unwrap_or("the split cannot rewrite its markup"),
                        link: link.shown,
                    },
                }
            })
            .collect();
        if text == source {
            return Ok((None, left));
        }
        // The same reader over the entry alone, so a cell or a title is read
        // from the rewritten source by the rule that read it before.
        let read = match &ask.shape {
            Shape::Table {
                id,
                title,
                fields,
                sections,
            } => {
                let table = format!("{}{text}\n", &ask.text[entry.header.clone()]);
                read_table(ask.file, &table, *id, title, fields, sections)
            }
            Shape::Blocks { level, heading_id } => {
                read_blocks(ask.file, &text, *level, *heading_id)
            }
        };
        let mut read = read.ok().filter(|read| read.len() == 1).ok_or(
            "the entry could not be read again with its links rewritten, so it was not split",
        )?;
        let mut moved = read.remove(0);
        moved.line = entry.line;
        // An identifier is a name and not a text, so the document takes the one
        // `entry` holds, and a link inside it is named.
        if moved.id != entry.id {
            if let Some(id) = &entry.id {
                left.insert(
                    0,
                    Unmoved {
                        heading: None,
                        link: LeftLink {
                            line: entry.line,
                            link: id.clone(),
                            why: "it is in the identifier",
                        },
                    },
                );
            }
        }
        Ok((Some(moved), left))
    }

    /// Where `written`, a destination of the register, is reached from the
    /// directory `to`, and why where it stays as written.
    fn reach(&self, written: &str, to: &str) -> (Reach, Option<&'static str>) {
        if written.is_empty()
            || written.starts_with('/')
            || headwater_doc::address::is_external(written)
        {
            return (Reach::Kept, None);
        }
        if let Some(fragment) = written.strip_prefix('#') {
            return match fragment.is_empty() {
                true => (Reach::Kept, None),
                false => (Reach::Left, Some(NO_HEADING)),
            };
        }
        let Some(register) = &self.path else {
            return (Reach::Left, Some("the register is outside the root"));
        };
        let from = directory_of(register);
        let split = written.find(['#', '?']).unwrap_or(written.len());
        let (path, rest) = written.split_at(split);
        if from == to && !path.is_empty() {
            return (Reach::Kept, None);
        }
        let target = match path.is_empty() {
            // A query alone names the register itself.
            true => segments(register),
            false => match relink::reached(&segments(from), path) {
                Some(target) => target,
                None => return (Reach::Left, Some("its path climbs above the root")),
            },
        };
        let mut destination = relink::relative(&segments(to), &target);
        // A path that names a directory by its last `/` still does.
        if path.ends_with('/') && !destination.is_empty() && !destination.ends_with('/') {
            destination.push('/');
        }
        // `./a:b.md` and `./` need their first segment, or the one reads as a
        // scheme and the other as nothing.
        if destination.is_empty() || headwater_doc::address::is_external(&destination) {
            destination.insert_str(0, "./");
        }
        (Reach::At(format!("{destination}{rest}")), None)
    }
}

const NO_HEADING: &str = "the new document has no heading for it";

/// A link that stays as written, and the heading it names where it names one
/// alone, which only the composed document answers.
struct Unmoved {
    link: LeftLink,
    heading: Option<String>,
}

/// The links of `left` to report for the composed document `text` at `path`: a
/// link to a heading alone is right where that document has the heading.
fn named(
    left: Vec<Unmoved>,
    text: &str,
    sites: &[headwater_resolve::sites::Site],
    path: &str,
) -> Vec<LeftLink> {
    let anchors = match left.iter().any(|link| link.heading.is_some()) {
        true => headwater_doc::parse(text)
            .map(|document| {
                let rule = headwater_resolve::sites::of(sites, path)
                    .map(|site| site.anchors)
                    .unwrap_or_default();
                headwater_doc::address::anchors_under(&document.body, rule)
            })
            .unwrap_or_default(),
        false => Vec::new(),
    };
    left.into_iter()
        .filter(|link| {
            link.heading
                .as_ref()
                .is_none_or(|heading| !anchors.contains(heading))
        })
        .map(|link| link.link)
        .collect()
}

/// A path of the tree as a destination spells it, where `%`, `#` and `?` in a
/// folder name would read as an escape, a fragment and a query.
fn segments(directory: &str) -> String {
    directory
        .replace('%', "%25")
        .replace('#', "%23")
        .replace('?', "%3F")
}

fn directory_of(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(directory, _)| directory)
}

/// `file`, which the caller spells as it likes, as a path from `root` with `/`
/// separators. `None` where it stands outside the root.
fn from_root(root: &std::path::Path, file: &str) -> Option<String> {
    let given = std::path::Path::new(file);
    let within = match given.is_absolute() {
        true => given
            .strip_prefix(root)
            .ok()
            .map(|path| path.to_string_lossy().replace('\\', "/")),
        false => Some(file.to_string()),
    };
    if let Some(path) = within.and_then(|path| relink::reached("", &path)) {
        return Some(path);
    }
    // A path that leaves the root and comes back, and a root spelled another
    // way than the file, are settled on disk.
    let root = root.canonicalize().ok()?;
    let at = root.join(given).canonicalize().ok()?;
    let within = at.strip_prefix(&root).ok()?;
    Some(within.to_string_lossy().replace('\\', "/"))
}

/// A file name that is the slug, or a sequence and a hyphen before it.
fn ends_in_slug(path: &str, slug: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    let Some(stem) = name.strip_suffix(".md") else {
        return false;
    };
    stem == slug
        || stem
            .split_once('-')
            .is_some_and(|(head, rest)| rest == slug && head.chars().all(|c| c.is_ascii_digit()))
}

/// `propose` refuses a title whose slug path a document already holds. The
/// split answers that case itself, so it asks again with a title no document
/// carries and takes the fields of that answer, with the title put back.
fn propose_untaken(
    sources: &Sources<'_>,
    ask: &Ask<'_>,
    title: &str,
) -> Result<crate::Plan, String> {
    let stand_in = format!("{title} split stand-in");
    let request = Request {
        kind: ask.kind,
        title: &stand_in,
        summary: None,
        now: ask.now,
        relates: &[],
        given: &[],
        place: ask.place(),
        drafted_by: ask.drafted_by,
    };
    let mut proposed = propose(sources, &request).map_err(|why| why.to_string())?;
    name(sources, &mut proposed, title);
    Ok(proposed)
}

/// Give a plan another title than the one `propose` read, which moves neither
/// the path nor the identifier it chose.
fn name(sources: &Sources<'_>, proposed: &mut crate::Plan, title: &str) {
    proposed.title = title.to_string();
    let name = sources.shape.facet_in_role("name").map(|f| f.name.clone());
    for field in &mut proposed.fields {
        if Some(&field.key) == name.as_ref() {
            field.value = title.to_string();
        }
    }
}

fn mapped_fields<'a>(shape: &'a Shape<'a>) -> Vec<(&'a str, &'a String)> {
    match shape {
        Shape::Table { fields, .. } => fields
            .iter()
            .map(|(column, facet)| (column.as_str(), facet))
            .collect(),
        Shape::Blocks { .. } => Vec::new(),
    }
}

/// The document, whole: the front matter `propose` decided with this entry's
/// identifier and values put in, then the entry's body.
fn compose(
    sources: &Sources<'_>,
    ask: &Ask<'_>,
    proposed: &crate::Plan,
    entry: &Entry,
    former: Option<(&str, &str)>,
) -> String {
    let quoted = crate::write::quoted;
    let mut out = String::from("---\n");
    if let Some(minting) = &proposed.minting {
        out.push_str(&format!("id: {}\n", minting.id));
    }
    let mut extra: Vec<&(String, String)> = entry.fields.iter().collect();
    for field in &proposed.fields {
        match extra.iter().position(|(facet, _)| facet == &field.key) {
            Some(at) => {
                let (facet, value) = extra.remove(at);
                out.push_str(&format!("{facet}: {}\n", quoted(value)));
            }
            None => match field.quoted {
                true => out.push_str(&format!("{}: {}\n", field.key, quoted(&field.value))),
                false => out.push_str(&format!("{}: {}\n", field.key, field.value)),
            },
        }
    }
    for (facet, value) in extra {
        out.push_str(&format!("{facet}: {}\n", quoted(value)));
    }
    if let Some((old, facet)) = former {
        out.push_str(&format!("{facet}:\n  - {}\n", quoted(old)));
    }
    out.push_str("provenance:\n  warrant: asserted\n");
    if let Some(drafted_by) = ask.drafted_by {
        out.push_str(&format!("  drafted_by: {}\n", quoted(drafted_by)));
    }
    out.push_str("---\n");
    let required = sources.shape.required_sections(ask.kind);
    // The sections owed at the values this document states: the entry's own
    // fields first, because they are written over the plan's, then the plan's
    // fields and the values its place gives. A section owed only in another
    // state gets no prompt, and one the entry supplies is written whatever the
    // condition says, because the text is the author's (HW-DR-0182).
    let owed = sources.shape.sections_owed_by(ask.kind, |facet| {
        entry
            .fields
            .iter()
            .find(|(name, _)| name == facet)
            .map(|(_, value)| value.as_str())
            .or_else(|| {
                proposed
                    .fields
                    .iter()
                    .find(|field| field.key == facet)
                    .map(|field| field.value.as_str())
            })
            .or_else(|| {
                proposed
                    .supplied
                    .iter()
                    .find(|(given, _)| given == facet)
                    .map(|(_, value)| value.as_str())
            })
    });
    let prompt = headwater_check::placeholder::SECTION_PROMPT;
    match &entry.body {
        Body::Sections(sections) => {
            out.push_str(&format!("\n# {}\n", proposed.title));
            for heading in &required {
                let supplied = sections
                    .iter()
                    .find(|(name, _)| name.eq_ignore_ascii_case(heading))
                    .map(|(_, text)| text.as_str())
                    .filter(|text| !text.trim().is_empty());
                let text = match supplied {
                    Some(text) => text,
                    None if owed.contains(heading) => prompt,
                    None => continue,
                };
                out.push_str(&format!("\n## {heading}\n\n{text}\n"));
            }
            for (name, text) in sections {
                if required
                    .iter()
                    .any(|heading| heading.eq_ignore_ascii_case(name))
                {
                    continue;
                }
                let text = match text.trim().is_empty() {
                    true => prompt,
                    false => text.as_str(),
                };
                out.push_str(&format!("\n## {name}\n\n{text}\n"));
            }
        }
        Body::Verbatim(text) => {
            // The block's bytes, unchanged, and after them a prompt for each
            // required section it does not hold at the second level.
            out.push_str(text);
            for heading in &owed {
                let held = text
                    .lines()
                    .any(|line| line.strip_prefix("## ").map(str::trim) == Some(heading));
                if !held {
                    if !out.ends_with('\n') {
                        out.push('\n');
                    }
                    out.push_str(&format!("\n## {heading}\n\n{prompt}\n"));
                }
            }
        }
    }
    out
}

/// Whether a line opens or closes a fenced code block, and with which fence.
fn fence(line: &str) -> Option<&str> {
    let trimmed = line.trim_start();
    if line.len() - trimmed.len() > 3 {
        return None;
    }
    ["```", "~~~"]
        .into_iter()
        .find(|fence| trimmed.starts_with(fence))
}

/// The cells of one table line, split on every `|` that is not escaped, with
/// the outer pipes taken off. A count from the source line, because a parser
/// pads or truncates a ragged row without a word.
fn cells(line: &str) -> Vec<String> {
    let mut trimmed = line.trim();
    if let Some(rest) = trimmed.strip_prefix('|') {
        trimmed = rest;
    }
    if trimmed.ends_with('|') && !trimmed.ends_with("\\|") {
        trimmed = &trimmed[..trimmed.len() - 1];
    }
    let mut out = Vec::new();
    let mut cell = String::new();
    let mut chars = trimmed.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'|') => {
                cell.push('|');
                chars.next();
            }
            '|' => out.push(std::mem::take(&mut cell).trim().to_string()),
            other => cell.push(other),
        }
    }
    out.push(cell.trim().to_string());
    out
}

fn is_delimiter(line: &str) -> bool {
    line.contains('-')
        && cells(line).iter().all(|cell| {
            let inner = cell.trim_start_matches(':').trim_end_matches(':');
            !inner.is_empty() && inner.chars().all(|c| c == '-')
        })
}

fn read_table(
    file: &str,
    text: &str,
    id: Option<&str>,
    title: &str,
    fields: &[(String, String)],
    sections: &[String],
) -> Result<Vec<Entry>, Vec<Refused>> {
    let refuse = |line: Option<usize>, why: String| Refused {
        path: file.to_string(),
        line,
        why,
    };
    let lines: Vec<&str> = text.lines().collect();
    // The byte each line starts at, so an entry names its own source.
    let starts: Vec<usize> = text
        .split_inclusive('\n')
        .scan(0, |offset, line| {
            let start = *offset;
            *offset += line.len();
            Some(start)
        })
        .collect();
    // Find every table: a line with a pipe, followed by a delimiter row.
    let mut tables: Vec<usize> = Vec::new();
    let mut in_fence: Option<&str> = None;
    let mut at = 0;
    while at < lines.len() {
        let line = lines[at];
        if let Some(open) = in_fence {
            if fence(line).is_some_and(|f| f == open) {
                in_fence = None;
            }
            at += 1;
            continue;
        }
        if let Some(f) = fence(line) {
            in_fence = Some(f);
            at += 1;
            continue;
        }
        if line.contains('|') && lines.get(at + 1).is_some_and(|next| is_delimiter(next)) {
            tables.push(at);
            at += 2;
            while at < lines.len() && !lines[at].trim().is_empty() && lines[at].contains('|') {
                at += 1;
            }
            continue;
        }
        at += 1;
    }
    let header_at = match tables.as_slice() {
        [] => {
            return Err(vec![refuse(
                None,
                "this file holds no pipe table".to_string(),
            )])
        }
        [one] => *one,
        [_, second, ..] => {
            return Err(vec![refuse(
                Some(second + 1),
                "this file holds a second pipe table, and the split reads one table a run, so \
                 rows of either would be left out without a word"
                    .to_string(),
            )])
        }
    };
    let header = cells(lines[header_at]);
    let mut refused = Vec::new();
    for (n, name) in header.iter().enumerate() {
        if header[..n].contains(name) {
            refused.push(refuse(
                Some(header_at + 1),
                format!("two columns are headed `{name}`, so a mapping of it names neither"),
            ));
        }
    }
    let column = |name: &str| header.iter().position(|h| h == name);
    let mut mapped: Vec<String> = Vec::new();
    let mut ask_for = |name: &str, refused: &mut Vec<Refused>| match column(name) {
        Some(at) => {
            mapped.push(name.to_string());
            Some(at)
        }
        None => {
            refused.push(refuse(
                Some(header_at + 1),
                format!(
                    "no column is headed `{name}`. The header is: {}",
                    header.join(" | ")
                ),
            ));
            None
        }
    };
    let id_at = id.and_then(|name| ask_for(name, &mut refused));
    let title_at = ask_for(title, &mut refused);
    let field_at: Vec<(Option<usize>, &String)> = fields
        .iter()
        .map(|(name, facet)| (ask_for(name, &mut refused), facet))
        .collect();
    let section_at: Vec<(Option<usize>, &String)> = sections
        .iter()
        .map(|name| (ask_for(name, &mut refused), name))
        .collect();
    let unmapped: Vec<&String> = header
        .iter()
        .filter(|name| !mapped.contains(name))
        .collect();
    if !unmapped.is_empty() {
        refused.push(refuse(
            Some(header_at + 1),
            format!(
                "every column maps to the identifier, the title, a facet or a section, so none is \
                 dropped, and these map to nothing: {}",
                unmapped
                    .iter()
                    .map(|name| format!("`{name}`"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        ));
    }
    if !refused.is_empty() {
        return Err(refused);
    }
    let title_at = title_at.unwrap_or_default();

    let mut entries = Vec::new();
    let mut row_at = header_at + 2;
    while row_at < lines.len() && !lines[row_at].trim().is_empty() && lines[row_at].contains('|') {
        let line = row_at + 1;
        let row = cells(lines[row_at]);
        let source = starts[row_at]..starts[row_at] + lines[row_at].len();
        row_at += 1;
        if row.len() != header.len() {
            refused.push(refuse(
                Some(line),
                format!(
                    "this row has {} cells and the header has {}, so it is a merged or ragged \
                     row whose cells cannot be matched to columns",
                    row.len(),
                    header.len()
                ),
            ));
            continue;
        }
        let entry_title = row[title_at].clone();
        if entry_title.is_empty() {
            refused.push(refuse(
                Some(line),
                format!(
                    "the `{title}` cell of this row is empty, and every document needs a title"
                ),
            ));
            continue;
        }
        entries.push(Entry {
            line,
            id: id_at.map(|at| row[at].clone()).filter(|id| !id.is_empty()),
            title: entry_title,
            fields: field_at
                .iter()
                .filter_map(|(at, facet)| at.map(|at| ((*facet).clone(), row[at].clone())))
                .filter(|(_, value)| !value.is_empty())
                .collect(),
            body: Body::Sections(
                section_at
                    .iter()
                    .filter_map(|(at, name)| at.map(|at| ((*name).clone(), row[at].clone())))
                    .collect(),
            ),
            source,
            header: starts[header_at]..starts[header_at + 2],
        });
    }
    match refused.is_empty() {
        true => Ok(entries),
        false => Err(refused),
    }
}

/// The ATX level of a heading line, and its text.
fn heading(line: &str) -> Option<(usize, &str)> {
    let hashes = line.chars().take_while(|c| *c == '#').count();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    let rest = &line[hashes..];
    match rest.is_empty() || rest.starts_with(' ') || rest.starts_with('\t') {
        true => Some((hashes, rest.trim().trim_end_matches('#').trim())),
        false => None,
    }
}

fn read_blocks(
    file: &str,
    text: &str,
    level: usize,
    heading_id: bool,
) -> Result<Vec<Entry>, Vec<Refused>> {
    let refuse = |line: Option<usize>, why: String| Refused {
        path: file.to_string(),
        line,
        why,
    };
    if !(1..=6).contains(&level) {
        return Err(vec![refuse(
            None,
            format!("a heading level is 1 to 6, and the split was given {level}"),
        )]);
    }
    // Each line with the byte offset it starts at, so a block's text is a
    // slice of the source and not a rebuilt copy.
    let mut starts = Vec::new();
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        starts.push((
            offset,
            line.trim_end_matches('\n').trim_end_matches('\r'),
            offset + line.len(),
        ));
        offset += line.len();
    }
    let mut refused = Vec::new();
    // (line number, heading text, start of the heading line, start of the
    // body), and the end of the body
    type Open = (usize, String, usize, usize);
    let mut blocks: Vec<(Open, usize)> = Vec::new();
    let mut open: Option<Open> = None;
    let mut in_fence: Option<&str> = None;
    // A heading above the entries' level, after the first entry: the line it
    // is on, and whether any text stood under it.
    let mut above: Option<usize> = None;
    for (n, (start, line, after)) in starts.iter().enumerate() {
        if let Some(f) = in_fence {
            if fence(line).is_some_and(|close| close == f) {
                in_fence = None;
            }
            continue;
        }
        if let Some(f) = fence(line) {
            in_fence = Some(f);
            if let Some(at) = above {
                refused.push(stray(file, at, level));
                above = None;
            }
            continue;
        }
        match heading(line) {
            Some((found, words)) if found <= level => {
                if let Some(block) = open.take() {
                    blocks.push((block, *start));
                }
                if found == level {
                    above = None;
                    open = Some((n + 1, words.to_string(), *start, *after));
                } else if !blocks.is_empty() {
                    above = Some(n + 1);
                }
            }
            _ => {
                if let Some(at) = above {
                    if !line.trim().is_empty() {
                        refused.push(stray(file, at, level));
                        above = None;
                    }
                }
            }
        }
    }
    if let Some(block) = open.take() {
        blocks.push((block, text.len()));
    }
    if blocks.is_empty() {
        return Err(vec![refuse(
            None,
            format!("this file holds no heading at level {level}, so it holds no entry"),
        )]);
    }
    let mut entries = Vec::new();
    for ((line, words, start, from), to) in blocks {
        let (id, title) = match heading_id {
            true => match words.split_once(char::is_whitespace) {
                Some((id, rest)) => (
                    Some(id.trim_end_matches([':', '.', ',']).to_string()),
                    rest.trim()
                        .trim_start_matches([':', '-', '\u{2013}', '\u{2014}', '.'])
                        .trim()
                        .to_string(),
                ),
                None => (
                    Some(words.trim_end_matches([':', '.']).to_string()),
                    String::new(),
                ),
            },
            false => (None, words.clone()),
        };
        if words.is_empty() || title.is_empty() {
            refused.push(refuse(
                Some(line),
                "this heading carries no title text, so the block has nothing to name its \
                 document by"
                    .to_string(),
            ));
            continue;
        }
        entries.push(Entry {
            line,
            id: id.filter(|id| !id.is_empty()),
            title,
            fields: Vec::new(),
            body: Body::Verbatim(text[from..to].to_string()),
            source: start..to,
            header: 0..0,
        });
    }
    match refused.is_empty() {
        true => Ok(entries),
        false => Err(refused),
    }
}

fn stray(file: &str, at: usize, level: usize) -> Refused {
    Refused {
        path: file.to_string(),
        line: Some(at),
        why: format!(
            "text stands under this heading and under no heading at level {level}, so it is a \
             block with no heading of its own and would belong to no document"
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ragged_row_is_counted_on_its_source_line() {
        assert_eq!(cells("| a | b | c |").len(), 3);
        assert_eq!(cells("| a | b |").len(), 2);
        assert_eq!(cells("| a \\| still a | b |"), vec!["a | still a", "b"]);
        assert_eq!(cells("a | b"), vec!["a", "b"]);
    }

    #[test]
    fn a_table_row_whose_cells_do_not_match_the_header_is_refused_by_line() {
        let text = "# R\n\n| ID | Title |\n|---|---|\n| A-1 | One |\n| A-2 | Two | extra |\n";
        let refused = read_table("r.md", text, Some("ID"), "Title", &[], &[])
            .err()
            .expect("the ragged row refuses");
        assert_eq!(refused.len(), 1);
        assert_eq!(refused[0].line, Some(6));
        assert!(
            refused[0].to_string().starts_with("r.md:6: "),
            "{}",
            refused[0]
        );
    }

    #[test]
    fn an_unmapped_column_is_refused_rather_than_dropped() {
        let text = "| ID | Title | Owner |\n|---|---|---|\n| A-1 | One | me |\n";
        let refused = read_table("r.md", text, Some("ID"), "Title", &[], &[])
            .err()
            .expect("Owner maps to nothing");
        assert!(refused[0].why.contains("`Owner`"), "{}", refused[0]);
    }

    #[test]
    fn a_block_body_is_the_section_bytes_without_its_heading_line() {
        let text = "# Register\n\nIntro.\n\n## A-1 First\n\nBody one.\n\n### Sub\n\nx\n## A-2 Second\nBody two.";
        let entries = read_blocks("r.md", text, 2, true).expect("two blocks");
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].id.as_deref(), Some("A-1"));
        assert_eq!(entries[0].title, "First");
        assert_eq!(entries[0].line, 5);
        match &entries[0].body {
            Body::Verbatim(text) => assert_eq!(text, "\nBody one.\n\n### Sub\n\nx\n"),
            Body::Sections(_) => panic!("a block is verbatim"),
        }
        match &entries[1].body {
            Body::Verbatim(text) => assert_eq!(text, "Body two."),
            Body::Sections(_) => panic!("a block is verbatim"),
        }
    }

    #[test]
    fn a_heading_inside_a_fence_opens_no_block() {
        let text = "## A-1 First\n\n```\n## not a heading\n```\n";
        let entries = read_blocks("r.md", text, 2, true).expect("one block");
        assert_eq!(entries.len(), 1);
    }

    #[test]
    fn text_under_a_higher_heading_after_the_entries_is_a_block_with_no_heading() {
        let text = "## A-1 First\n\nOne.\n\n# Appendix\n\nStray text.\n";
        let refused = read_blocks("r.md", text, 2, true).err().expect("refused");
        assert_eq!(refused[0].line, Some(5));
    }

    #[test]
    fn a_heading_with_no_title_is_refused_by_line() {
        let text = "## A-1 First\n\nOne.\n\n## A-2\n\nTwo.\n";
        let refused = read_blocks("r.md", text, 2, true).err().expect("refused");
        assert_eq!(refused[0].line, Some(5));
    }

    #[test]
    fn a_file_name_ends_in_a_slug_with_or_without_a_sequence() {
        assert!(ends_in_slug("docs/r/0003-the-pump.md", "the-pump"));
        assert!(ends_in_slug("docs/r/the-pump.md", "the-pump"));
        assert!(!ends_in_slug("docs/r/0003-not-the-pump.md", "the-pump"));
    }

    /// Where each kind of destination goes from a register at
    /// `docs/a b/c#/r.md` into `docs/new`.
    #[test]
    fn a_destination_of_the_register_is_written_from_the_new_directory_or_kept() {
        let register = |path: Option<&str>| Register {
            path: path.map(str::to_string),
            links: Links::default(),
        };
        let at = register(Some("docs/a b/c#/r.md"));
        let to = |written: &str| at.reach(written, "docs/new").0;
        for (written, expected) in [
            ("x.md", "../a b/c%23/x.md"),
            ("./x.md?q=1#y", "../a b/c%23/x.md?q=1#y"),
            ("../x.md", "../a b/x.md"),
            ("guide/", "../a b/c%23/guide/"),
            ("../../new/x.md", "x.md"),
            ("../../new/", "../new/"),
            ("../../../", "../../"),
            ("?q=1", "../a b/c%23/r.md?q=1"),
            ("../../new/x:y.md", "./x:y.md"),
        ] {
            assert_eq!(to(written), Reach::At(expected.to_string()), "{written}");
        }
        for written in ["/x.md", "https://x.example", "mailto:a@b.example", "#", ""] {
            assert_eq!(to(written), Reach::Kept, "{written}");
        }
        for written in ["#x", "../../../../x.md"] {
            assert_eq!(to(written), Reach::Left, "{written}");
        }
        // A document beside its register keeps the author's spelling, and a
        // register outside the root has no path to count from.
        assert_eq!(at.reach("./x.md", "docs/a b/c#").0, Reach::Kept);
        let outside = register(None);
        assert_eq!(
            outside.reach("x.md", "docs/new"),
            (Reach::Left, Some("the register is outside the root"))
        );
        assert_eq!(outside.reach("/x.md", "docs/new").0, Reach::Kept);
    }

    /// The anchors of a new document are the ones the site that holds it
    /// gives, as `link.fragment.unresolved` reads them.
    #[test]
    fn a_heading_is_looked_for_by_the_anchor_rule_of_the_site() {
        let unmoved = |heading: &str| Unmoved {
            heading: Some(heading.to_string()),
            link: LeftLink {
                line: 1,
                link: heading.to_string(),
                why: NO_HEADING,
            },
        };
        let site = headwater_resolve::sites::Site {
            written: "docs".to_string(),
            root: "docs".to_string(),
            page_extension: None,
            anchors: headwater_doc::address::AnchorRule::Vitepress,
        };
        let text = "---\nid: X\n---\n\n# X\n\n## 2.0 Release\n";
        for (sites, expected) in [(vec![site], "20-release"), (Vec::new(), "_2-0-release")] {
            let left = vec![unmoved("20-release"), unmoved("_2-0-release")];
            let named = named(left, text, &sites, "docs/r/x.md");
            let links: Vec<&str> = named.iter().map(|left| left.link.as_str()).collect();
            assert_eq!(links, [expected]);
        }
    }

    #[test]
    fn a_register_path_is_read_from_the_root_however_it_is_spelled() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let name = root.file_name().expect("a name").to_string_lossy();
        for spelled in [
            "src/split.rs".to_string(),
            "./src/../src/split.rs".to_string(),
            format!("{}/src/split.rs", root.display()),
            format!("{}/src/../src/split.rs", root.display()),
            format!("../{name}/src/split.rs"),
        ] {
            assert_eq!(
                from_root(root, &spelled).as_deref(),
                Some("src/split.rs"),
                "{spelled}"
            );
        }
        assert_eq!(from_root(root, "../doc/src/lib.rs"), None);
    }
}
