// SPDX-License-Identifier: Apache-2.0
//! Applying the patches a run produced: `headwater check --fix`.
//!
//! [The check layer](../../../../docs/spec/check-layer.md#fixability) fixes what may
//! be offered: "A fix is offered only when it is **mechanical and total** — one
//! correct outcome, derivable without judgment." [`headwater_check::Patch`] is
//! that offer, and this module is the only thing that acts on one.
//!
//! # Why it lives beside the scaffolder
//!
//! Because [`crate::write::splice`] is here. The named example of a mechanical
//! fix is "add a missing reciprocal link", and the splice already writes
//! exactly that: one edge half into a target document's front matter, across
//! the three shapes a target can be in. A second writer into one `relations:`
//! block would disagree with the first the day a document nested differently.
//! So [`Patch::Half`] reaches the splice rather than a copy of it, and this
//! module holds the second shape only.
//!
//! # The guarantee, and it is the splice's guarantee applied to prose
//!
//! The splice assumes an indentation that no declaration states, and it is safe
//! because it parses its own result and looks for the half it wrote. A patch
//! over prose needs the same shape of promise against
//! [`headwater_doc::sentences`], which
//! [the check layer](../../../../docs/spec/check-layer.md#the-correctness-roots) holds
//! as a correctness root: a rewrite at a wrong span **corrupts a document**
//! rather than reporting a wrong line.
//!
//! So a text patch passes four guards, and every failure is a refusal with
//! nothing written for that file.
//!
//! 1. **The patch is in the body.** Its range opens after the front-matter
//!    block. A prose rule reads prose, and a facet is a different writer with a
//!    different read-back.
//! 2. **The bytes are what the check read.** `expect` states what the check
//!    believed lay at the offset, and this is where the belief meets the file.
//!    A code span, a link and a block quote each reach a rule with their markup
//!    removed, so an offset taken from the text a reader sees can land early;
//!    this guard is what catches that, whatever the cause.
//! 3. **The patch lies inside one authored run that reads every byte it
//!    spans.** A patch that straddled two runs would be a patch over markup,
//!    and a run whose source spends more bytes than its text reads has no
//!    offset arithmetic that holds.
//! 4. **The result re-reads as the same document with the substitution in it.**
//!    The patched text is parsed again. Every block keeps its kind, its quote
//!    depth, its run count and its soft breaks; every run keeps its ownership;
//!    every link keeps its destination and its form; and every run's text is the
//!    text it had, with the substitutions this run made and no others.
//!
//! Guard 4 is the one that makes the other three insurance rather than the
//! promise. A patch that landed inside a link's destination, or that turned a
//! word into markup, changes the parse — and the parse is what is compared.
//!
//! # A facet write is a third writer, and it rewrites only a value
//!
//! [`Patch::Facets`] replaces the value of a top-level scalar facet that the
//! front matter already declares, and it adds no key. Its guards are
//! `set_facets`'s: the parsed value and the key's own line both read as the
//! value the check saw, and the result reads back with the written values
//! moved and nothing else, which is the read-back [`crate::migrate`] states
//! for a replaced value. It runs after the text patches, whose offsets are into the file as it stood.
//!
//! # A relocation deletes a key, and the splice writes what it held
//!
//! [`Patch::Relocate`] is the first writer that removes a key from front
//! matter. It deletes a top-level key whose name is a relation, and each
//! identifier the key held becomes a half the splice writes under
//! `relations:`. The deletion's guard is that the key reads as the
//! identifiers the check read, and its read-back is the one
//! [HW-OBL-0103](../../../../docs/obligations/0103-the-front-matter-half-of-a-patch-has-no-writer.md)
//! states: the scalars of the source by key path, in source order, minus each
//! one under the removed key, and the body byte for byte. It runs after the
//! facet writes and before the splice, so its halves join the halves other
//! rules owe and each one is written once.
//!
//! # A removal cuts one line out of the source and rewrites nothing else
//!
//! [`Patch::Remove`] deletes a top-level key whose value the folder already
//! supplies, or a relation key whose value names no target. The value is a
//! scalar or an empty list. It does not join lines again, as the two writers above
//! do, because that turns each CRLF of the body into LF and the read-back then
//! refuses the file. It finds the key in the parsed front matter and cuts the
//! bytes of its line out of the raw source, the line end included. A comment
//! after the value stays, on a line of its own. The read-back is the one
//! [HW-OBL-0103](../../../../docs/obligations/0103-the-front-matter-half-of-a-patch-has-no-writer.md)
//! states for a deletion. It runs after the facet writes, and a key one of
//! them wrote is not removed.
//!
//! # A re-point swaps one claim, and a destination edit rides with the text
//!
//! [`Patch::Repoint`] replaces the path a claim of the identifier store
//! holds, after a folder move. It never reaches `one_file`'s parse, because a
//! claim is not Markdown: [`repoint`] reads it as a compare-and-swap and
//! composes it into [`Composed::files`], so it lands in the batch with the
//! links. [`Patch::Destination`] rewrites a link destination at the range the
//! check named, in the back-to-front pass of the text patches, and the
//! read-back expects exactly those destinations to change. A claim waits for
//! its links: see [`compose_holding`].
//!
//! # One file at a time, and all of a file or none of it
//!
//! [`crate::write::apply`] puts every file of a scaffold on the tree or none of
//! them, because a half-written scaffold leaves an edge with one end. A fix is
//! not that shape. Each file's patches are independent of every other file's,
//! and a refusal over one document is no evidence about another. So the unit is
//! the file: all of its patches land or none of them do, and a refusal is
//! reported beside the files that did land.
//!
//! That sentence used to say *composes every file before it writes any*, which
//! was a claim about the phase that cannot fail standing in for the phase that
//! can: composition finished, and the write beneath it was a loop that stopped
//! on its first error. Both writers now go through [`crate::tree::Reserved`].
//! [`apply`] here calls [`crate::tree::Reserved::over`] for the edits to files
//! that exist, and for nothing else. A fix also creates files: [`make`] creates
//! each one [`compose`] planned, claim files of
//! [`headwater_check::claim`]'s store included, with `create_new` and never
//! over a file that is there. The caller runs it after [`apply`].

use crate::write::splice;
use crate::{Half, Refusal};
use headwater_check::link_path::Unpatched;
use headwater_check::Patch;
use headwater_doc::body::{Block, Body, Ownership, Run};
use std::collections::BTreeMap;
use std::path::Path;

/// One file, patched and not yet on disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fixed {
    pub path: String,
    pub text: String,
    /// How many patches this file took.
    pub applied: usize,
}

/// Why a file was not fixed. A closed set, for the reason [`Refusal`] is one: a
/// test is written against a name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The file a patch names could not be read, or does not parse as it
    /// stands.
    Unreadable { path: String, why: String },
    /// The patch opens inside the front-matter block. See guard 1.
    NotInTheBody { path: String, at: usize },
    /// The bytes at the offset are not the bytes the check read. See guard 2.
    Moved {
        path: String,
        at: usize,
        expected: String,
        found: String,
    },
    /// No single authored run holds the range, or the run that does spends
    /// more bytes than its text reads. See guard 3.
    Unanchored { path: String, at: usize },
    /// Two patches want the same bytes.
    Overlapping { path: String, at: usize },
    /// The result no longer parses. See guard 4.
    Unparseable { path: String, why: String },
    /// The result parses and reads as a different document. See guard 4.
    Unrecognizable { path: String, why: String },
    /// The reciprocal half did not splice. The reason is the scaffolder's own.
    HalfUnwritable { path: String, why: String },
    /// A [`Patch::Create`] met a path that is already there, or a create that
    /// the operating system refused. See [`make`]: the create is the test, so
    /// an occupied path arrives here as `AlreadyExists` and never as an
    /// overwrite.
    Uncreatable { path: String, why: String },
    /// A [`Patch::Facets`] found a facet absent, not a plain scalar on its
    /// own line, or holding a value other than the one the check read, or
    /// the result did not read back as the values it wrote.
    FacetUnwritable { path: String, why: String },
    /// A [`Patch::Relocate`] found the key absent, not at the top level on
    /// lines of its own, or holding other identifiers than the check read, or
    /// the deletion did not read back as the source minus that key.
    KeyUnmovable { path: String, why: String },
    /// A [`Patch::Remove`] found the key absent, not a scalar or an empty list
    /// on one line of its own, or holding another value than the check read, or the deletion
    /// did not read back as the source minus that key.
    KeyUnremovable { path: String, why: String },
    /// A [`Patch::Repoint`] found the claim not a regular file, a symbolic
    /// link, more than one line, or a line other than the path the check read.
    /// The compare failed, so nothing is swapped.
    ClaimUnrepointable { path: String, why: String },
    /// A text patch names a file that is not Markdown and opens with no
    /// front-matter block, such as a document whose front matter is a comment
    /// header (HW-DR-0149). Its text is code, and this writer only rewrites
    /// prose.
    NotMarkdown { path: String },
}

impl Refused {
    pub fn path(&self) -> &str {
        match self {
            Refused::Unreadable { path, .. }
            | Refused::NotInTheBody { path, .. }
            | Refused::Moved { path, .. }
            | Refused::Unanchored { path, .. }
            | Refused::Overlapping { path, .. }
            | Refused::Unparseable { path, .. }
            | Refused::Unrecognizable { path, .. }
            | Refused::HalfUnwritable { path, .. }
            | Refused::Uncreatable { path, .. }
            | Refused::FacetUnwritable { path, .. }
            | Refused::KeyUnmovable { path, .. }
            | Refused::KeyUnremovable { path, .. }
            | Refused::ClaimUnrepointable { path, .. }
            | Refused::NotMarkdown { path } => path,
        }
    }
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refused::Unreadable { path, why } => write!(f, "{path} cannot be read: {why}"),
            Refused::NotMarkdown { path } => write!(
                f,
                "{path} is not Markdown and opens with no `---` block, so its text is code, and \
                 this writer only rewrites prose"
            ),
            Refused::NotInTheBody { path, at } => write!(
                f,
                "the patch at byte {at} of {path} opens inside the front-matter block, and this \
                 writer only rewrites prose"
            ),
            Refused::Moved {
                path,
                at,
                expected,
                found,
            } => write!(
                f,
                "{path} holds `{found}` at byte {at} where the check read `{expected}`, so the \
                 file moved under the run and nothing is written"
            ),
            Refused::Unanchored { path, at } => write!(
                f,
                "no single run of authored prose in {path} holds byte {at} and reads every byte \
                 it spans, so no offset here is safe to rewrite"
            ),
            Refused::Overlapping { path, at } => write!(
                f,
                "two patches over {path} both want byte {at}, and this writer applies neither"
            ),
            Refused::Unparseable { path, why } => write!(
                f,
                "the patched {path} does not parse: {why}. Nothing is written"
            ),
            Refused::Unrecognizable { path, why } => write!(
                f,
                "the patched {path} parses and reads as a different document: {why}. Nothing is \
                 written"
            ),
            Refused::HalfUnwritable { path, why } => write!(f, "{path}: {why}"),
            Refused::Uncreatable { path, why } => write!(
                f,
                "{path} was not made: {why}. This writer creates and never overwrites, because a \
                 file of the identifier claim store is the only record of who minted an \
                 identifier and nothing repairs one that was written over"
            ),
            Refused::FacetUnwritable { path, why } => {
                write!(f, "{path}: {why}. Nothing is written")
            }
            Refused::KeyUnmovable { path, why } => {
                write!(f, "{path}: {why}. Nothing is written")
            }
            Refused::KeyUnremovable { path, why } => {
                write!(f, "{path}: {why}. Nothing is written")
            }
            Refused::ClaimUnrepointable { path, why } => write!(
                f,
                "{path} was not re-pointed: {why}. A claim is re-pointed only from the path the \
                 check read, so nothing is written"
            ),
        }
    }
}

/// What one `--fix` run would do to a tree, composed and not yet written.
#[derive(Clone, Debug, Default)]
pub struct Composed {
    /// In path order, so two runs over one tree report the same thing.
    pub files: Vec<Fixed>,
    /// The files this run would make, which are not documents and which no
    /// entry of `files` can carry: every member of that list is read off the
    /// tree first and these are not there. In path order, on the same terms.
    pub created: Vec<Fixed>,
    pub refused: Vec<Refused>,
    /// Each link that kept a claim where it is, because it rests on the
    /// claim's move and was refused, held back or offered no patch, as one
    /// line for standard error. See [`compose_holding`].
    pub waiting: Vec<String>,
}

impl Composed {
    pub fn is_empty(&self) -> bool {
        self.files.is_empty() && self.created.is_empty() && self.refused.is_empty()
    }
}

/// Compose every file the patches touch, and write none.
///
/// The caller writes them, so a dry run and a real one differ by one loop
/// rather than by a second composer. That is [`crate::write::compose`]'s rule,
/// and it holds here for the same reason.
pub fn compose(root: &Path, patches: &[Patch]) -> Composed {
    compose_holding(root, patches, &[], &[])
}

/// [`compose`], with the patches a `--path` filter held back and the dead
/// links that rest on a move and carry no patch.
///
/// **A claim waits for its links.** After a claim names the new path of a
/// moved document, nothing says where the old one went, so the next run can
/// not rewrite a link that still names it. So a [`Patch::Repoint`] is dropped
/// where a [`Patch::Destination`] that names its claim was refused here or is
/// in `held`, and [`Composed::waiting`] says so. A run with no filter then
/// completes the work. A link in `unpatched` holds its claims too, and only a
/// person can release them, by repairing the link (#2526). A suppressed
/// finding is in none of the lists, because its author asked for the text to
/// stand.
///
/// **A claim not made yet waits as well**, where a link to a shelf's generated
/// index names it. [`headwater_check::moved`] proves that move by every claim
/// of the shelf, and a claim made at the new path would end the proof.
pub fn compose_holding(
    root: &Path,
    patches: &[Patch],
    held: &[Patch],
    unpatched: &[Unpatched],
) -> Composed {
    let mut grouped: BTreeMap<&str, Vec<&Patch>> = BTreeMap::new();
    let mut making: BTreeMap<&str, &str> = BTreeMap::new();
    let mut repointing: BTreeMap<&str, (&str, &str)> = BTreeMap::new();
    for patch in patches {
        match patch {
            // A file that is not there is not a file this composer reads, so
            // it takes the other half of this function and never `one_file`.
            Patch::Create { path, contents } => {
                making.insert(path.as_str(), contents.as_str());
            }
            // A claim is not Markdown, so it never reaches `one_file`'s parse.
            Patch::Repoint { path, from, to } => {
                repointing.insert(path.as_str(), (from.as_str(), to.as_str()));
            }
            _ => grouped.entry(patch.path()).or_default().push(patch),
        }
    }
    let mut out = Composed::default();
    for (path, patches) in grouped {
        match one_file(root, path, &patches) {
            Ok(Some(fixed)) => out.files.push(fixed),
            Ok(None) => {}
            Err(refused) => out.refused.push(refused),
        }
    }
    // The links that did not land, by the claims they rest on.
    let refused: Vec<String> = out
        .refused
        .iter()
        .map(|refusal| refusal.path().to_string())
        .collect();
    let behind = |claim: &str| {
        let rests = |patch: &&Patch| match patch {
            Patch::Destination { claims, .. } => claims.iter().any(|named| named == claim),
            _ => false,
        };
        held.iter()
            .filter(rests)
            .map(|patch| (patch.path(), written(patch), "held back by `--path`"))
            .chain(
                patches
                    .iter()
                    .filter(rests)
                    .filter(|patch| refused.iter().any(|path| path == patch.path()))
                    .map(|patch| (patch.path(), written(patch), "refused")),
            )
            .next()
    };
    // What waits, by the link it waits for, so that one link is one line
    // however many claims rest on it.
    let mut behind_a_patch: BTreeMap<(&str, &str, &str), Vec<Waits<'_>>> = BTreeMap::new();
    let mut behind_a_person: BTreeMap<usize, Vec<Waits<'_>>> = BTreeMap::new();
    let mut waits = |claim, from| {
        let link = behind(claim);
        if let Some(link) = link {
            behind_a_patch.entry(link).or_default().push((claim, from));
        }
        let mut dead = false;
        for (at, link) in unpatched.iter().enumerate() {
            if link.claims.iter().any(|named| named == claim) {
                behind_a_person.entry(at).or_default().push((claim, from));
                dead = true;
            }
        }
        link.is_some() || dead
    };
    making.retain(|path, _| !waits(path, None));
    repointing.retain(|path, (from, _)| !waits(path, Some(from)));
    for ((path, link, why), claims) in behind_a_patch {
        out.waiting.push(format!(
            "headwater: {}: the link `{link}` in {path} rests on {} move and was {why}, so {}. Run \
             `headwater check --fix` again with no `--path`",
            still(&claims),
            its(&claims, "its", "their"),
            its(&claims, "the claim waits for it", "the claims wait for it"),
        ));
    }
    for (at, claims) in behind_a_person {
        let link = &unpatched[at];
        out.waiting.push(format!(
            "headwater: {}: the link `{}` at {}:{} rests on {} move and has no patch, so {}. \
             Repair the link by hand, then run `headwater check --fix` again",
            still(&claims),
            link.destination,
            link.path,
            link.line,
            its(&claims, "its", "their"),
            its(&claims, "the claim waits for it", "the claims wait for it"),
        ));
    }
    for (path, (from, to)) in repointing {
        match repoint(root, path, from, to) {
            Ok(fixed) => out.files.push(fixed),
            Err(refused) => out.refused.push(refused),
        }
    }
    out.files.sort_by(|one, other| one.path.cmp(&other.path));
    for (path, contents) in making {
        // The path is not tested here. `make` creates, and the create is the
        // test: a `std::path::Path::exists` in front of it would be a second
        // answer with a window between the two, and the window is exactly
        // where a concurrent mint lands.
        out.created.push(Fixed {
            path: path.to_string(),
            text: contents.to_string(),
            applied: 1,
        });
    }
    out
}

/// The destination a link patch replaces, as the author wrote it.
fn written(patch: &Patch) -> &str {
    match patch {
        Patch::Destination { from, .. } => from,
        _ => "",
    }
}

/// A claim that waits for a link: its file, and the path it names, which is
/// absent for a claim that is not made yet.
type Waits<'a> = (&'a str, Option<&'a str>);

/// What one waiting link keeps as it is: one claim by its path, and several
/// by their count and the first of them.
fn still(claims: &[Waits<'_>]) -> String {
    match claims {
        [(path, Some(from))] => format!("{path} still names {from}"),
        [(path, None)] => format!("{path} is not made"),
        _ => format!(
            "{} claims are not written, {} the first",
            claims.len(),
            claims.first().map(|(path, _)| *path).unwrap_or_default()
        ),
    }
}

/// `one` for a single claim and `several` for more.
fn its<'a>(claims: &[Waits<'_>], one: &'a str, several: &'a str) -> &'a str {
    match claims.len() {
        1 => one,
        _ => several,
    }
}

/// One claim, re-pointed from the path the check read to the path its holder
/// stands at, and composed rather than written.
///
/// **A compare-and-swap.** The entry has to be a regular file, not reached
/// through a symbolic link, holding exactly one line that reads `from`. Any
/// other state is a refusal, so the fact this replaces is the fact the check
/// read and no other. The line end is kept: a claim that ended in CRLF still
/// does. It writes the file that is there and never creates, empties or
/// deletes one, and [`apply`] puts it on the tree in the batch with the links,
/// so the claim and the links land or roll back together.
fn repoint(root: &Path, path: &str, from: &str, to: &str) -> Result<Fixed, Refused> {
    let refuse = |why: String| Refused::ClaimUnrepointable {
        path: path.to_string(),
        why,
    };
    let at = root.join(path);
    let meta = std::fs::symlink_metadata(&at).map_err(|error| refuse(error.to_string()))?;
    if !meta.is_file() {
        return Err(refuse(
            "it is not a regular file, and a symbolic link is not one".to_string(),
        ));
    }
    let held = std::fs::read_to_string(&at).map_err(|error| refuse(error.to_string()))?;
    let end = match held.strip_prefix(from) {
        Some("\n") => "\n",
        Some("\r\n") => "\r\n",
        Some("") => "",
        _ => {
            return Err(refuse(format!(
                "it holds `{}` where the check read `{from}`",
                held.escape_debug()
            )))
        }
    };
    Ok(Fixed {
        path: path.to_string(),
        text: format!("{to}{end}"),
        applied: 1,
    })
}

/// Make every file [`compose`] planned to create, and undo the lot on a
/// failure.
///
/// **Create-new, never truncate-or-create.** Each file is opened with
/// `create_new`, so the test for an existing file and the create are one
/// syscall and there is no window between them. `AlreadyExists` is a refusal
/// like every other error. That is a data-loss bar rather than a preference:
/// a file of [`headwater_check::claim`]'s store is the only record of which
/// document minted an identifier, the tree does not hold it, and a mint never
/// modifies one, so a fixer that overwrote a claim would destroy a fact no
/// later run can reconstruct. The one claim a fix changes is a re-point after
/// a folder move, and [`repoint`] composes it as a compare-and-swap rather
/// than through this function.
///
/// The undo unlinks the paths this call created, and nothing else. A path that
/// `create_new` refused was not made here, so it is not removed here.
pub fn make(root: &Path, files: &[Fixed]) -> Result<(), Refused> {
    let mut made: Vec<std::path::PathBuf> = Vec::new();
    let undo = |made: &[std::path::PathBuf]| {
        for path in made {
            let _ = std::fs::remove_file(path);
        }
    };
    for file in files {
        let at = root.join(&file.path);
        let refuse = |why: String| Refused::Uncreatable {
            path: file.path.clone(),
            why,
        };
        if let Some(parent) = at.parent() {
            if let Err(error) = std::fs::create_dir_all(parent) {
                undo(&made);
                return Err(refuse(error.to_string()));
            }
        }
        let handle = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&at);
        let mut handle = match handle {
            Ok(handle) => handle,
            Err(error) => {
                undo(&made);
                return Err(refuse(error.to_string()));
            }
        };
        made.push(at.clone());
        if let Err(error) = std::io::Write::write_all(&mut handle, file.text.as_bytes()) {
            undo(&made);
            return Err(refuse(error.to_string()));
        }
    }
    Ok(())
}

/// Write what [`compose`] produced, all of it or none of it.
///
/// The batch goes through [`crate::tree::Reserved`], which is the one writer in
/// this crate that puts a set of files on a tree. A loop of `std::fs::write`
/// here would stop on the first failure with every file before it written, and
/// `--fix` would then have applied part of a corrections patch with nothing
/// saying which part.
pub fn apply(root: &Path, files: &[Fixed]) -> Result<(), Refused> {
    let composed = files
        .iter()
        .map(|file| crate::tree::Composed {
            path: file.path.clone(),
            text: file.text.clone(),
        })
        .collect();
    let unreadable = |path: String, why: String| Refused::Unreadable { path, why };
    crate::tree::Reserved::over(root, composed)
        .map_err(|unopened| unreadable(unopened.path, unopened.why))?
        .commit()
        .map_err(|halted| unreadable(halted.path().to_string(), halted.to_string()))?;
    Ok(())
}

/// Every patch over one file, or a refusal and nothing written.
///
/// The text patches go first and the halves after them. A splice puts lines
/// into the front matter, which moves every byte of the body along, so an
/// offset the check computed is an offset into the file before the splice.
fn one_file(root: &Path, path: &str, patches: &[&Patch]) -> Result<Option<Fixed>, Refused> {
    let source = std::fs::read_to_string(root.join(path)).map_err(|error| Refused::Unreadable {
        path: path.to_string(),
        why: error.to_string(),
    })?;

    let text: Vec<&Patch> = patches
        .iter()
        .copied()
        .filter(|patch| matches!(patch, Patch::Text { .. } | Patch::Destination { .. }))
        .collect();
    let mut halves = halves_of(path, patches);

    let mut patched = match text.is_empty() {
        true => source.clone(),
        false => substitute(path, &source, &text)?,
    };
    // After the text patches, whose offsets are into the file as it stood,
    // and before a splice, which reads the front matter this writes.
    let (with_facets, facets) = set_facets(path, &patched, patches)?;
    patched = with_facets;
    // After the facet writes: a key one of them wrote is not removed.
    let (without_restated, removed) = remove_keys(path, &patched, patches)?;
    patched = without_restated;
    // The deletion before the splice, so the halves it owes go into the block
    // with the halves other rules owe, each once.
    let (without_keys, moved, owed) = relocate(path, &patched, patches)?;
    patched = without_keys;
    for half in owed {
        if !halves
            .iter()
            .any(|have| have.relation == half.relation && have.id == half.id)
        {
            halves.push(half);
        }
    }
    for half in &halves {
        patched = splice(&patched, half).map_err(|refusal| match refusal {
            Refusal::ReciprocalUnwritable { path, why } => Refused::HalfUnwritable { path, why },
            other => Refused::HalfUnwritable {
                path: path.to_string(),
                why: other.to_string(),
            },
        })?;
    }
    if patched == source {
        return Ok(None);
    }
    Ok(Some(Fixed {
        path: path.to_string(),
        text: patched,
        applied: text.len() + facets + removed + moved + halves.len(),
    }))
}

/// Every [`Patch::Facets`] over one file, and how many of them landed.
///
/// Each write names a top-level key of the front-matter block and the value
/// the check read there. The guard is two readings of that value, and both
/// have to agree with `expect`: the parsed front matter, and the text of the
/// key's own line. A value that spans lines or carries a comment fails the
/// second, so the line this writer replaces is always the whole value. The
/// result is parsed again, and it has to read as the source with the written
/// values moved and nothing else: the body byte for byte, and every scalar of
/// the front matter by key path, which is [`crate::migrate`]'s read-back.
///
/// Two patches can name one facet, where two successors each report one
/// target. The first in patch order lands, and a later one that names a facet
/// this run already wrote is not applied: its `expect` held against the file
/// as it stood and no longer holds against the file as written, and one run
/// writes one stamp.
fn set_facets(path: &str, source: &str, patches: &[&Patch]) -> Result<(String, usize), Refused> {
    let refuse = |why: String| Refused::FacetUnwritable {
        path: path.to_string(),
        why,
    };
    let scalar_of = |parsed: &headwater_doc::Document, facet: &str| -> Option<String> {
        parsed
            .facets
            .get(facet)
            .and_then(|value| value.value.as_scalar())
            .map(|scalar| scalar.text.clone())
    };
    let mut current = source.to_string();
    let mut written: Vec<&str> = Vec::new();
    let mut landed = 0;
    for patch in patches {
        let Patch::Facets { set, .. } = patch else {
            continue;
        };
        if set
            .iter()
            .any(|(facet, _, _)| written.contains(&facet.as_str()))
        {
            continue;
        }
        let parsed = headwater_doc::parse(&current)
            .map_err(|errors| refuse(format!("{} parse errors before the write", errors.len())))?;
        let mut lines: Vec<String> = current.lines().map(str::to_string).collect();
        if lines.first().map(String::as_str) != Some("---") {
            return Err(refuse(
                "the file opens with no front-matter block".to_string(),
            ));
        }
        let close = lines
            .iter()
            .enumerate()
            .skip(1)
            .find(|(_, line)| line.as_str() == "---")
            .map(|(position, _)| position)
            .ok_or_else(|| refuse("the front-matter block is never closed".to_string()))?;
        for (facet, expect, value) in set {
            let read = scalar_of(&parsed, facet);
            if read.as_deref() != Some(expect.as_str()) {
                return Err(refuse(format!(
                    "`{facet}` reads {} where the check read `{expect}`",
                    match read {
                        Some(read) => format!("`{read}`"),
                        None => "as no scalar".to_string(),
                    }
                )));
            }
            let key = format!("{facet}:");
            let at = (1..close)
                .find(|&position| lines[position].starts_with(&key))
                .ok_or_else(|| refuse(format!("no line of the front matter opens with `{key}`")))?;
            let rest = lines[at][key.len()..].trim();
            let bare = rest
                .strip_prefix('"')
                .and_then(|rest| rest.strip_suffix('"'))
                .or_else(|| {
                    rest.strip_prefix('\'')
                        .and_then(|rest| rest.strip_suffix('\''))
                })
                .unwrap_or(rest);
            if bare != expect {
                return Err(refuse(format!(
                    "the line of `{facet}` holds `{rest}`, which is not the whole value \
                     `{expect}`, so replacing the line is not safe"
                )));
            }
            lines[at] = format!("{key} {value}");
        }
        let mut next = lines.join("\n");
        if current.ends_with('\n') {
            next.push('\n');
        }
        let reread = headwater_doc::parse(&next)
            .map_err(|errors| refuse(format!("{} parse errors after the write", errors.len())))?;
        // The read-back `crate::migrate` states for a replaced value: the
        // body byte for byte, and every scalar of the front matter by key path
        // in document order, with the written ones moved and no others.
        let was = current.get(parsed.block.end.offset..).unwrap_or_default();
        let now = next.get(reread.block.end.offset..).unwrap_or_default();
        if was != now {
            return Err(refuse(
                "the bytes after the front matter are not the bytes they were".to_string(),
            ));
        }
        let expected: Vec<(String, String)> = crate::migrate::scalars(&parsed.facets, "")
            .into_iter()
            .map(
                |(at, text, _)| match set.iter().find(|(facet, _, _)| *facet == at) {
                    Some((_, _, value)) => (at, value.clone()),
                    None => (at, text),
                },
            )
            .collect();
        let read: Vec<(String, String)> = crate::migrate::scalars(&reread.facets, "")
            .into_iter()
            .map(|(at, text, _)| (at, text))
            .collect();
        if expected != read {
            return Err(refuse(
                "the front matter does not read back as the values written and no others"
                    .to_string(),
            ));
        }
        written.extend(set.iter().map(|(facet, _, _)| facet.as_str()));
        current = next;
        landed += 1;
    }
    Ok((current, landed))
}

/// Every [`Patch::Relocate`] over one file: the keys deleted, how many, and
/// the halves the deletions owe the block.
///
/// The guard is the value the check read: the key, at the top level, reads as
/// exactly the identifiers the patch names, in their order. The key's lines
/// are its own line and every line after it that is indented or opens a block
/// sequence item, so the value is whatever the key held and nothing after it.
/// The result is parsed again and has to read as the source minus that key:
/// the body byte for byte, and the scalars of the front matter by key path,
/// in source order, minus each one under the removed key, which is the
/// read-back
/// [HW-OBL-0103](../../../../docs/obligations/0103-the-front-matter-half-of-a-patch-has-no-writer.md)
/// states for a deletion. The halves are written after this by the splice,
/// which reads its own result back.
fn relocate(
    path: &str,
    source: &str,
    patches: &[&Patch],
) -> Result<(String, usize, Vec<Half>), Refused> {
    let refuse = |why: String| Refused::KeyUnmovable {
        path: path.to_string(),
        why,
    };
    let mut current = source.to_string();
    let mut owed: Vec<Half> = Vec::new();
    let mut landed = 0;
    for patch in patches {
        let Patch::Relocate { key, ids, .. } = patch else {
            continue;
        };
        let parsed = headwater_doc::parse(&current)
            .map_err(|errors| refuse(format!("{} parse errors before the move", errors.len())))?;
        let read: Option<Vec<String>> =
            parsed.facets.get(key).and_then(|value| match &value.value {
                headwater_yaml::Value::Scalar(scalar) => Some(vec![scalar.text.clone()]),
                headwater_yaml::Value::Seq(items) => items
                    .iter()
                    .map(|item| item.value.as_scalar().map(|scalar| scalar.text.clone()))
                    .collect(),
                headwater_yaml::Value::Map(_) => None,
            });
        if read.as_ref() != Some(ids) {
            return Err(refuse(format!(
                "`{key}` does not read as `{}`, which the check read",
                ids.join(", ")
            )));
        }
        let mut lines: Vec<String> = current.lines().map(str::to_string).collect();
        if lines.first().map(String::as_str) != Some("---") {
            return Err(refuse(
                "the file opens with no front-matter block".to_string(),
            ));
        }
        let close = lines
            .iter()
            .enumerate()
            .skip(1)
            .find(|(_, line)| line.as_str() == "---")
            .map(|(position, _)| position)
            .ok_or_else(|| refuse("the front-matter block is never closed".to_string()))?;
        let opened = format!("{key}:");
        let first = (1..close)
            .find(|&position| {
                lines[position]
                    .strip_prefix(&opened)
                    .is_some_and(|rest| rest.is_empty() || rest.starts_with([' ', '\t']))
            })
            .ok_or_else(|| refuse(format!("no line of the front matter opens with `{opened}`")))?;
        let last = (first + 1..close)
            .take_while(|&position| {
                let line = &lines[position];
                line.starts_with([' ', '\t']) || line == "-" || line.starts_with("- ")
            })
            .last()
            .unwrap_or(first);
        lines.drain(first..=last);
        let mut next = lines.join("\n");
        if current.ends_with('\n') {
            next.push('\n');
        }
        let reread = headwater_doc::parse(&next)
            .map_err(|errors| refuse(format!("{} parse errors after the move", errors.len())))?;
        let was = current.get(parsed.block.end.offset..).unwrap_or_default();
        let now = next.get(reread.block.end.offset..).unwrap_or_default();
        if was != now {
            return Err(refuse(
                "the bytes after the front matter are not the bytes they were".to_string(),
            ));
        }
        let under = |at: &str| {
            at == key.as_str()
                || at
                    .strip_prefix(key.as_str())
                    .is_some_and(|rest| rest.starts_with(['.', '[']))
        };
        let expected: Vec<(String, String)> = crate::migrate::scalars(&parsed.facets, "")
            .into_iter()
            .filter(|(at, _, _)| !under(at))
            .map(|(at, text, _)| (at, text))
            .collect();
        let read: Vec<(String, String)> = crate::migrate::scalars(&reread.facets, "")
            .into_iter()
            .map(|(at, text, _)| (at, text))
            .collect();
        if expected != read {
            return Err(refuse(format!(
                "the front matter does not read back as the source minus `{key}`"
            )));
        }
        for id in ids {
            if !owed
                .iter()
                .any(|half| &half.relation == key && half.identity() == [id.as_str()])
            {
                owed.push(Half {
                    path: path.to_string(),
                    relation: key.clone(),
                    id: id.clone(),
                    members: None,
                    attributes: Vec::new(),
                });
            }
        }
        current = next;
        landed += 1;
    }
    Ok((current, landed, owed))
}

/// Every [`Patch::Remove`] over one file, and how many of them landed.
///
/// The guard is two readings of the value, and both have to agree with
/// `expect`: the parsed front matter, and the bytes of the key's own line. The
/// key opens its line, and the value ends on it, so the line is the whole
/// entry. After the value the line holds nothing, or white space and a
/// comment. Any other byte there, such as a flow mapping or a quote that does
/// not close, is a refusal. An empty list reads as `[]`, and a list with an
/// item reads as no text, so it is a refusal whatever `expect` is.
///
/// The writer cuts the line out of the raw source, its line end included, and
/// so keeps every other byte, a CRLF included. A comment after the value is
/// the author's, so it stays as the whole of that line, with the same line
/// end. The result is parsed again and has to read as the source minus that
/// key: the body byte for byte, and the scalars of the front matter by key
/// path, in source order, minus the removed one, which is the read-back
/// [HW-OBL-0103](../../../../docs/obligations/0103-the-front-matter-half-of-a-patch-has-no-writer.md)
/// states for a deletion.
///
/// A key that a [`Patch::Facets`] of this run names is not removed, as
/// [`set_facets`] skips a second write of one facet. The value it wrote is not
/// the value this patch expects, so the removal would refuse the whole file.
fn remove_keys(path: &str, source: &str, patches: &[&Patch]) -> Result<(String, usize), Refused> {
    let refuse = |why: String| Refused::KeyUnremovable {
        path: path.to_string(),
        why,
    };
    let written: Vec<&str> = patches
        .iter()
        .filter_map(|patch| match patch {
            Patch::Facets { set, .. } => Some(set),
            _ => None,
        })
        .flatten()
        .map(|(facet, _, _)| facet.as_str())
        .collect();
    let mut current = source.to_string();
    let mut removed: Vec<&str> = Vec::new();
    for patch in patches {
        let Patch::Remove { key, expect, .. } = patch else {
            continue;
        };
        if written.contains(&key.as_str()) || removed.contains(&key.as_str()) {
            continue;
        }
        let opening = current.strip_prefix('\u{feff}').unwrap_or(&current);
        if !(opening.starts_with("---\n") || opening.starts_with("---\r\n")) {
            return Err(refuse(
                "the file opens with no front-matter block".to_string(),
            ));
        }
        let parsed = headwater_doc::parse(&current).map_err(|errors| {
            refuse(format!("{} parse errors before the removal", errors.len()))
        })?;
        let entry = parsed
            .facets
            .entry(key)
            .ok_or_else(|| refuse(format!("the front matter holds no `{key}`")))?;
        let read = match &entry.value.value {
            headwater_yaml::Value::Scalar(scalar) => Some(scalar.text.as_str()),
            headwater_yaml::Value::Seq(items) if items.is_empty() => Some("[]"),
            _ => None,
        };
        if read != Some(expect.as_str()) {
            return Err(refuse(format!(
                "`{key}` reads {} where the check read `{expect}`",
                match read {
                    Some(read) => format!("`{read}`"),
                    None => format!("as {}", entry.value.value.kind_name()),
                }
            )));
        }
        let start = entry.key.span.start.offset;
        if start == 0 || current.as_bytes().get(start - 1) != Some(&b'\n') {
            return Err(refuse(format!("`{key}` does not open a line of its own")));
        }
        // The line, its content and its end. A file whose last line has no
        // end is not front matter, because the closing fence follows.
        let newline = current[start..]
            .find('\n')
            .map(|at| start + at)
            .ok_or_else(|| refuse("the front-matter block is never closed".to_string()))?;
        let content_end = match current.as_bytes().get(newline.wrapping_sub(1)) {
            Some(b'\r') if newline > start => newline - 1,
            _ => newline,
        };
        let ending = &current[content_end..=newline];
        if entry.value.span.end.offset > content_end {
            return Err(refuse(format!(
                "the value of `{key}` runs past the line of the key, so removing the line is \
                 not safe"
            )));
        }
        let line = &current[start..content_end];
        let comment = comment_after(line, key, expect).map_err(refuse)?;
        let kept = match comment.is_empty() {
            true => String::new(),
            false => format!("{comment}{ending}"),
        };
        let next = format!("{}{kept}{}", &current[..start], &current[newline + 1..]);
        reads_back_without(&current, &parsed, &next, key).map_err(refuse)?;
        removed.push(key.as_str());
        current = next;
    }
    Ok((current, removed.len()))
}

/// The comment that follows the value on the line of `key`, or the empty
/// string where none does, when the line is `key:`, the value `expect` alone
/// (plain, in one pair of quotes with no escape, or `[]` with any white space
/// inside), and at most white space and a `#` comment after it. White space
/// can stand before the colon, as YAML allows. Anything else is the reason for a refusal.
///
/// The parser reads most lines that fail here as another value or refuses
/// them first, and this is the second reading of the same line: the writer
/// cuts bytes, so it holds the bytes and not only the parse.
fn comment_after<'a>(line: &'a str, key: &str, expect: &str) -> Result<&'a str, String> {
    let blank = [' ', '\t'];
    let rest = line
        .strip_prefix(key)
        .and_then(|rest| rest.trim_start_matches(blank).strip_prefix(':'))
        .filter(|rest| rest.is_empty() || rest.starts_with(blank))
        .ok_or_else(|| format!("the line of `{key}` does not open with `{key}:`"))?
        .trim_start_matches(blank);
    let empty_list = rest
        .strip_prefix('[')
        .and_then(|rest| rest.trim_start_matches(blank).strip_prefix(']'));
    let (value, after) = match rest.chars().next() {
        Some('[') if empty_list.is_some() => ("[]", empty_list.unwrap_or_default()),
        // The key has no value, which the parser reads as `~`. White space
        // stands before this `#`, so it opens a comment.
        None | Some('#') => ("~", rest),
        Some(quote @ ('"' | '\'')) => {
            let inner = &rest[1..];
            let close = inner
                .find(quote)
                .ok_or_else(|| format!("the quoted value of `{key}` does not close on its line"))?;
            (&inner[..close], &inner[close + 1..])
        }
        _ => match rest.find(" #").or_else(|| rest.find("\t#")) {
            Some(at) => (rest[..at].trim_end_matches([' ', '\t']), &rest[at..]),
            None => (rest.trim_end_matches([' ', '\t']), ""),
        },
    };
    if value != expect {
        return Err(format!(
            "the line of `{key}` holds `{line}`, which is not the value `{expect}` alone, so \
             removing the line is not safe"
        ));
    }
    let comment = after.trim_start_matches([' ', '\t']);
    if !(comment.is_empty() || comment.starts_with('#')) {
        return Err(format!(
            "the line of `{key}` holds `{line}`, which is more than the value and a comment, so \
             removing the line is not safe"
        ));
    }
    Ok(comment)
}

/// Whether `next` reads as `source` minus the top-level scalar `key`: the
/// body byte for byte, and the scalars of the front matter by key path, in
/// source order, minus that one, which is the read-back
/// [HW-OBL-0103](../../../../docs/obligations/0103-the-front-matter-half-of-a-patch-has-no-writer.md)
/// states for a deletion.
///
/// [`remove_keys`] cuts one line whose bytes [`comment_after`] has read, so
/// no input found so far reaches the refusal through it. The read-back is the
/// statement of what the writer promises, and it is held on its own terms by
/// the tests of this function.
fn reads_back_without(
    source: &str,
    parsed: &headwater_doc::Document,
    next: &str,
    key: &str,
) -> Result<(), String> {
    let reread = headwater_doc::parse(next)
        .map_err(|errors| format!("{} parse errors after the removal", errors.len()))?;
    let was = source.get(parsed.block.end.offset..).unwrap_or_default();
    let now = next.get(reread.block.end.offset..).unwrap_or_default();
    if was != now {
        return Err("the bytes after the front matter are not the bytes they were".to_string());
    }
    let expected: Vec<(String, String)> = crate::migrate::scalars(&parsed.facets, "")
        .into_iter()
        .filter(|(at, _, _)| at != key)
        .map(|(at, text, _)| (at, text))
        .collect();
    let read: Vec<(String, String)> = crate::migrate::scalars(&reread.facets, "")
        .into_iter()
        .map(|(at, text, _)| (at, text))
        .collect();
    if expected != read {
        return Err(format!(
            "the front matter does not read back as the source minus `{key}`"
        ));
    }
    Ok(())
}

/// The halves this file owes, each one once.
///
/// Two documents can each declare the same missing half of one pair, and the
/// splice would then write it twice. Two halves are one where they name one
/// target member for member, and never by the joined `id` of a list, which a
/// scalar target with a comma in it would equal (#2016).
fn halves_of(path: &str, patches: &[&Patch]) -> Vec<Half> {
    let mut out: Vec<Half> = Vec::new();
    for patch in patches {
        let Patch::Half {
            relation,
            id,
            members,
            attributes,
            ..
        } = patch
        else {
            continue;
        };
        let half = Half {
            path: path.to_string(),
            relation: relation.clone(),
            id: id.clone(),
            members: members.clone(),
            attributes: attributes.clone(),
        };
        if out
            .iter()
            .any(|known| known.relation == half.relation && known.identity() == half.identity())
        {
            continue;
        }
        out.push(half);
    }
    out
}

/// Every text patch over one file, under the four guards.
fn substitute(path: &str, source: &str, patches: &[&Patch]) -> Result<String, Refused> {
    // A file with no front matter is prose that no kind binds: a path a
    // language regime lists outside the corpus root (HW-DR-0084). It reads as
    // prose, and so does its read-back. A file that opened with a block keeps
    // the strict reading on both sides, so a patch that lost the block is
    // refused as it always was.
    let prose = headwater_doc::parse(source).is_err_and(|errors| {
        errors
            .iter()
            .any(|error| error.reason == headwater_doc::Reason::NoFrontMatter)
    });
    // Prose is Markdown. A file that is not, and that opens with no block, is
    // code: a document on a shelf that declares a comment form carries its
    // front matter in a comment header, and a Markdown scan of its code would
    // patch a comment line as if it were a sentence (HW-DR-0149).
    if prose && !path.ends_with(".md") {
        return Err(Refused::NotMarkdown {
            path: path.to_string(),
        });
    }
    let read = |text: &str| match prose {
        true => headwater_doc::parse_prose(text),
        false => headwater_doc::parse(text),
    };
    let before = read(source).map_err(|errors| Refused::Unreadable {
        path: path.to_string(),
        why: format!("{} parse errors", errors.len()),
    })?;

    // Sorted by offset, so the overlap test is a comparison with the last one
    // taken and the application below runs backwards over a stable order.
    let mut ordered: Vec<(usize, usize, &str, &str)> = Vec::new();
    // The rewritten destinations, which no authored run holds, so guard 3 is
    // not theirs. The read-back holds them instead: each link whose
    // destination is written at one of them reads the new destination, and
    // every other link reads the one it had.
    let mut destinations: Vec<(usize, usize, &str, &str)> = Vec::new();
    for patch in patches {
        if let Patch::Destination {
            start,
            end,
            from,
            to,
            ..
        } = patch
        {
            // Guard 1.
            if *start < before.block.end.offset {
                return Err(Refused::NotInTheBody {
                    path: path.to_string(),
                    at: *start,
                });
            }
            // Guard 2: the destination the check read, written once in the
            // range it named.
            let Some(at) = written_destination(source, *start, *end, from) else {
                return Err(Refused::Moved {
                    path: path.to_string(),
                    at: *start,
                    expected: from.clone(),
                    found: source.get(*start..*end).unwrap_or_default().to_string(),
                });
            };
            let edit = (at, at + from.len(), from.as_str(), to.as_str());
            // Two links that share one definition give one edit.
            if !destinations.contains(&edit) {
                destinations.push(edit);
            }
            continue;
        }
        let Patch::Text {
            start,
            end,
            expect,
            replacement,
            ..
        } = patch
        else {
            continue;
        };
        // Guard 1.
        if *start < before.block.end.offset {
            return Err(Refused::NotInTheBody {
                path: path.to_string(),
                at: *start,
            });
        }
        // Guard 2.
        let found = source.get(*start..*end).unwrap_or_default();
        if found != expect.as_str() {
            return Err(Refused::Moved {
                path: path.to_string(),
                at: *start,
                expected: expect.clone(),
                found: found.to_string(),
            });
        }
        // Guard 3.
        if anchoring(&before.body, *start, *end).is_none() {
            return Err(Refused::Unanchored {
                path: path.to_string(),
                at: *start,
            });
        }
        ordered.push((*start, *end, expect, replacement));
    }
    let mut edits: Vec<(usize, usize, &str, &str)> =
        ordered.iter().chain(&destinations).copied().collect();
    edits.sort_by_key(|(start, end, _, _)| (*start, *end));
    for pair in edits.windows(2) {
        if pair[0].1 > pair[1].0 {
            return Err(Refused::Overlapping {
                path: path.to_string(),
                at: pair[1].0,
            });
        }
    }
    ordered.sort_by_key(|(start, end, _, _)| (*start, *end));

    let mut patched = source.to_string();
    for (start, end, _, replacement) in edits.iter().rev() {
        patched.replace_range(*start..*end, replacement);
    }

    // Guard 4. The read back.
    let after = read(&patched).map_err(|errors| Refused::Unparseable {
        path: path.to_string(),
        why: format!("{} parse errors", errors.len()),
    })?;
    match recognizable(&before.body, &after.body, &ordered, &destinations) {
        Ok(()) => Ok(patched),
        Err(why) => Err(Refused::Unrecognizable {
            path: path.to_string(),
            why,
        }),
    }
}

/// Where the destination `from` is written inside `start..end`, and nothing
/// unless it is written there exactly once.
///
/// It follows `](` in an inline link and `]:` in a reference definition, after
/// optional white space and an optional `<`, and something that ends a
/// destination follows it: white space, `)`, `>`, or the end of the range. A
/// plain search for `from` would be wrong, because `[0001-one.md](0001-one.md)`
/// writes it twice.
fn written_destination(source: &str, start: usize, end: usize, from: &str) -> Option<usize> {
    let range = source.get(start..end)?;
    let mut found = Vec::new();
    for opener in ["](", "]:"] {
        for (at, _) in range.match_indices(opener) {
            let rest = &range[at + opener.len()..];
            let trimmed = rest.trim_start_matches([' ', '\t', '\r', '\n']);
            let trimmed = trimmed.strip_prefix('<').unwrap_or(trimmed);
            let Some(after) = trimmed.strip_prefix(from) else {
                continue;
            };
            if !(after.is_empty() || after.starts_with([' ', '\t', '\r', '\n', ')', '>'])) {
                continue;
            }
            found.push(start + (range.len() - trimmed.len()));
        }
    }
    match found.as_slice() {
        [at] => Some(*at),
        _ => None,
    }
}

/// The run that holds a range, and nothing where no single run does.
///
/// Authored prose, and a run that reads every byte it spans. A range that
/// straddles two runs crosses markup the parser removed, and a run whose source
/// is wider than its text has no offset arithmetic that holds.
fn anchoring(body: &Body, start: usize, end: usize) -> Option<(&Block, &Run)> {
    body.blocks
        .iter()
        .filter(|block| block.quote_depth == 0)
        .flat_map(|block| block.runs.iter().map(move |run| (block, run)))
        .find(|(_, run)| {
            run.ownership == Ownership::Authored
                && run.span.start.offset <= start
                && end <= run.span.end.offset
                && run.span.end.offset - run.span.start.offset == run.text.len()
        })
}

/// Whether the patched body is the original body with these substitutions in
/// it, and nothing else.
fn recognizable(
    before: &Body,
    after: &Body,
    patches: &[(usize, usize, &str, &str)],
    destinations: &[(usize, usize, &str, &str)],
) -> Result<(), String> {
    if before.blocks.len() != after.blocks.len() {
        return Err(format!(
            "it holds {} blocks where the original held {}",
            after.blocks.len(),
            before.blocks.len()
        ));
    }
    if before.links.len() != after.links.len() {
        return Err(format!(
            "it holds {} links where the original held {}",
            after.links.len(),
            before.links.len()
        ));
    }
    for (was, is) in before.links.iter().zip(&after.links) {
        // A link whose destination is written at a rewritten range reads the
        // new destination: inside the link for an inline one, and inside its
        // definition for one that takes it from there.
        let written = |at: usize| {
            let inside =
                |span: headwater_yaml::Span| span.start.offset <= at && at < span.end.offset;
            match was.definition {
                Some(definition) => inside(definition),
                None => inside(was.span),
            }
        };
        let expected = destinations
            .iter()
            .find(|(at, _, from, _)| written(*at) && *from == was.destination)
            .map_or(was.destination.as_str(), |(_, _, _, to)| *to);
        if expected != is.destination || was.form != is.form || was.image != is.image {
            return Err(format!(
                "the link to `{}` is not the one it was",
                was.destination
            ));
        }
    }
    for (index, (was, is)) in before.blocks.iter().zip(&after.blocks).enumerate() {
        if was.kind != is.kind || was.quote_depth != is.quote_depth {
            return Err(format!("block {index} is not the kind of block it was"));
        }
        if was.runs.len() != is.runs.len() || was.soft_breaks.len() != is.soft_breaks.len() {
            return Err(format!("block {index} is not built of the runs it was"));
        }
        for (position, (was, is)) in was.runs.iter().zip(&is.runs).enumerate() {
            if was.ownership != is.ownership {
                return Err(format!(
                    "run {position} of block {index} is now {} text",
                    is.ownership.name()
                ));
            }
            let expected = expected_text(was, patches);
            if expected != is.text {
                return Err(format!(
                    "run {position} of block {index} reads `{}` where this fix expected `{expected}`",
                    is.text
                ));
            }
        }
    }
    Ok(())
}

/// One run's text, with the substitutions that fall inside it applied.
fn expected_text(run: &Run, patches: &[(usize, usize, &str, &str)]) -> String {
    let (from, to) = (run.span.start.offset, run.span.end.offset);
    let mut text = run.text.clone();
    if to - from != run.text.len() {
        return text;
    }
    for (start, end, _, replacement) in patches.iter().rev() {
        if *start >= from && *end <= to {
            text.replace_range((start - from)..(end - from), replacement);
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text_patch(path: &str, source: &str, word: &str, replacement: &str) -> Patch {
        let at = source.find(word).expect("the word is in the source");
        Patch::Text {
            path: path.to_string(),
            start: at,
            end: at + word.len(),
            expect: word.to_string(),
            replacement: replacement.to_string(),
        }
    }

    fn tree(files: &[(&str, &str)]) -> tempdir::Dir {
        tempdir::Dir::with(files)
    }

    const DOC: &str = "---\nid: D-1\n---\n\n# A title\n\nThe behaviour of a check.\n";

    #[test]
    fn a_substitution_lands_and_the_rest_of_the_file_is_untouched() {
        let dir = tree(&[("a.md", DOC)]);
        let composed = compose(
            dir.path(),
            &[text_patch("a.md", DOC, "behaviour", "behavior")],
        );
        assert!(composed.refused.is_empty(), "{:?}", composed.refused);
        assert_eq!(composed.files.len(), 1);
        assert_eq!(
            composed.files[0].text,
            "---\nid: D-1\n---\n\n# A title\n\nThe behavior of a check.\n"
        );
    }

    /// Guard 2, and the case the verifier of this change reaches for first. A
    /// patch computed over one version of a file and applied to another names
    /// bytes that hold something else.
    #[test]
    fn a_file_that_moved_under_the_patch_is_refused_with_nothing_written() {
        let dir = tree(&[(
            "a.md",
            "---\nid: D-1\n---\n\n# A title\n\nQuite other words here.\n",
        )]);
        let composed = compose(
            dir.path(),
            &[text_patch("a.md", DOC, "behaviour", "behavior")],
        );
        assert!(composed.files.is_empty());
        assert!(
            matches!(composed.refused[0], Refused::Moved { .. }),
            "{:?}",
            composed.refused
        );
    }

    /// Guard 3. A code span reaches a rule with its backticks gone, so an
    /// offset from the text a reader sees lands one byte early. The bytes at
    /// that offset are the word, so guard 2 passes and this one refuses.
    #[test]
    fn an_offset_inside_a_code_span_is_refused() {
        let source = "---\nid: D-1\n---\n\n# A title\n\nThe `behaviour` flag.\n";
        let dir = tree(&[("a.md", source)]);
        let composed = compose(
            dir.path(),
            &[text_patch("a.md", source, "behaviour", "behavior")],
        );
        assert!(composed.files.is_empty());
        assert!(
            matches!(composed.refused[0], Refused::Unanchored { .. }),
            "{:?}",
            composed.refused
        );
    }

    /// The same for a quotation. [Authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md) puts another author's words outside
    /// every lexical rule, and this is that rule at the write end.
    #[test]
    fn an_offset_inside_a_block_quote_is_refused() {
        let source = "---\nid: D-1\n---\n\n# A title\n\n> The behaviour they describe.\n";
        let dir = tree(&[("a.md", source)]);
        let composed = compose(
            dir.path(),
            &[text_patch("a.md", source, "behaviour", "behavior")],
        );
        assert!(composed.files.is_empty());
        assert!(
            matches!(composed.refused[0], Refused::Unanchored { .. }),
            "{:?}",
            composed.refused
        );
    }

    /// A link's text is authored prose, so this one lands — and the link's
    /// destination and form survive it, which is what guard 4 compares.
    #[test]
    fn a_substitution_inside_a_links_text_lands_and_keeps_the_link() {
        let source = "---\nid: D-1\n---\n\n# A title\n\nRead [the behaviour note](x.md) first.\n";
        let dir = tree(&[("a.md", source)]);
        let composed = compose(
            dir.path(),
            &[text_patch("a.md", source, "behaviour", "behavior")],
        );
        assert!(composed.refused.is_empty(), "{:?}", composed.refused);
        assert!(composed.files[0].text.contains("[the behavior note](x.md)"));
    }

    /// Guard 1. Front matter has its own writer and its own read-back.
    #[test]
    fn an_offset_inside_the_front_matter_is_refused() {
        let source = "---\nid: D-1\nname: behaviour\n---\n\n# A title\n\nWords.\n";
        let dir = tree(&[("a.md", source)]);
        let composed = compose(
            dir.path(),
            &[text_patch("a.md", source, "behaviour", "behavior")],
        );
        assert!(composed.files.is_empty());
        assert!(
            matches!(composed.refused[0], Refused::NotInTheBody { .. }),
            "{:?}",
            composed.refused
        );
    }

    /// Guard 4, and the reason it is the promise rather than insurance. A
    /// replacement that reads as markup changes the parse, and the parse is
    /// what is compared.
    #[test]
    fn a_replacement_that_reads_as_markup_is_refused() {
        let dir = tree(&[("a.md", DOC)]);
        let composed = compose(
            dir.path(),
            &[text_patch("a.md", DOC, "behaviour", "beha`viou`r")],
        );
        assert!(composed.files.is_empty());
        assert!(
            matches!(composed.refused[0], Refused::Unrecognizable { .. }),
            "{:?}",
            composed.refused
        );
    }

    #[test]
    fn two_patches_over_one_range_are_refused_together() {
        let dir = tree(&[("a.md", DOC)]);
        let composed = compose(
            dir.path(),
            &[
                text_patch("a.md", DOC, "behaviour", "behavior"),
                text_patch("a.md", DOC, "behaviou", "behavio"),
            ],
        );
        assert!(composed.files.is_empty());
        assert!(
            matches!(composed.refused[0], Refused::Overlapping { .. }),
            "{:?}",
            composed.refused
        );
    }

    /// Several patches over one file all land, and the later offsets are not
    /// moved by the earlier substitutions.
    #[test]
    fn two_substitutions_in_one_file_both_land_at_the_bytes_they_named() {
        let source =
            "---\nid: D-1\n---\n\n# A title\n\nThe behaviour of it.\n\nA catalogue of them.\n";
        let dir = tree(&[("a.md", source)]);
        let composed = compose(
            dir.path(),
            &[
                text_patch("a.md", source, "behaviour", "behavior"),
                text_patch("a.md", source, "catalogue", "catalog"),
            ],
        );
        assert!(composed.refused.is_empty(), "{:?}", composed.refused);
        assert_eq!(composed.files[0].applied, 2);
        assert!(composed.files[0].text.contains("The behavior of it."));
        assert!(composed.files[0].text.contains("A catalog of them."));
    }

    /// A reciprocal half goes through the splice, and the splice is the one
    /// writer into a `relations:` block.
    #[test]
    fn a_half_is_written_by_the_splice() {
        let source = "---\nid: D-2\nrelations:\n  cites:\n    - D-9\n---\n\n# Two\n\nWords.\n";
        let dir = tree(&[("b.md", source)]);
        let composed = compose(
            dir.path(),
            &[Patch::Half {
                path: "b.md".to_string(),
                relation: "cited_by".to_string(),
                id: "D-1".to_string(),
                members: None,
                attributes: Vec::new(),
            }],
        );
        assert!(composed.refused.is_empty(), "{:?}", composed.refused);
        assert!(composed.files[0].text.contains("  cited_by:\n    - D-1\n"));
    }

    /// A half with an attribute over a bare entry that names the same target
    /// replaces that entry with the mapping form, and reads it back. This is
    /// the patch `headwater_check::suspect` offers to record a digest (#952).
    #[test]
    fn a_half_with_an_attribute_turns_a_bare_entry_into_the_mapping_form() {
        let source = "---\nid: D-2\nrelations:\n  governs:\n    - .githooks/pre-commit\n    - engine/README.md\n---\n\n# Two\n\nWords.\n";
        let dir = tree(&[("b.md", source)]);
        let composed = compose(
            dir.path(),
            &[Patch::Half {
                path: "b.md".to_string(),
                relation: "governs".to_string(),
                id: ".githooks/pre-commit".to_string(),
                members: None,
                attributes: vec![("verified_revision".to_string(), "sha256:ab".to_string())],
            }],
        );
        assert!(composed.refused.is_empty(), "{:?}", composed.refused);
        assert_eq!(
            composed.files[0].text,
            "---\nid: D-2\nrelations:\n  governs:\n    - to: .githooks/pre-commit\n      verified_revision: sha256:ab\n    - engine/README.md\n---\n\n# Two\n\nWords.\n"
        );
    }

    /// A recorded digest that moved is replaced in place, and the entry keeps
    /// the attributes the patch carries beside it.
    #[test]
    fn a_half_with_an_attribute_replaces_the_value_an_entry_already_holds() {
        let source = "---\nid: D-2\nrelations:\n  governs:\n    - to: .githooks/pre-commit\n      cue: the gate\n      verified_revision: sha256:old\n---\n\n# Two\n\nWords.\n";
        let dir = tree(&[("b.md", source)]);
        let composed = compose(
            dir.path(),
            &[Patch::Half {
                path: "b.md".to_string(),
                relation: "governs".to_string(),
                id: ".githooks/pre-commit".to_string(),
                members: None,
                attributes: vec![
                    ("cue".to_string(), "the gate".to_string()),
                    ("verified_revision".to_string(), "sha256:new".to_string()),
                ],
            }],
        );
        assert!(composed.refused.is_empty(), "{:?}", composed.refused);
        let text = &composed.files[0].text;
        assert!(
            text.contains("      verified_revision: sha256:new\n"),
            "{text}"
        );
        assert!(text.contains("      cue: the gate\n"), "{text}");
        assert!(!text.contains("sha256:old"), "{text}");
        assert_eq!(text.matches(".githooks/pre-commit").count(), 1, "{text}");
    }

    /// The same half asked for twice writes it once. Two documents can each
    /// report the pair.
    #[test]
    fn one_half_asked_for_twice_is_written_once() {
        let source = "---\nid: D-2\n---\n\n# Two\n\nWords.\n";
        let dir = tree(&[("b.md", source)]);
        let half = Patch::Half {
            path: "b.md".to_string(),
            relation: "cited_by".to_string(),
            id: "D-1".to_string(),
            members: None,
            attributes: Vec::new(),
        };
        let composed = compose(dir.path(), &[half.clone(), half]);
        assert!(composed.refused.is_empty(), "{:?}", composed.refused);
        assert_eq!(composed.files[0].text.matches("- D-1").count(), 1);
    }

    /// Two halves are one only where they name one target member for member.
    /// A list `[a, b]` and a scalar target whose text is `a, b` share their
    /// joined `id`, and they are two targets, so neither is dropped as the
    /// other's repeat (#2016).
    #[test]
    fn a_list_half_and_a_scalar_with_its_joined_text_are_two_halves() {
        let half = |members: Option<Vec<String>>| Patch::Half {
            path: "b.md".to_string(),
            relation: "governs".to_string(),
            id: "a, b".to_string(),
            members,
            attributes: Vec::new(),
        };
        let list = half(Some(vec!["a".to_string(), "b".to_string()]));
        let scalar = half(None);
        let halves = halves_of("b.md", &[&list, &scalar, &list]);
        let identities: Vec<Vec<&str>> = halves.iter().map(Half::identity).collect();
        assert_eq!(identities, vec![vec!["a", "b"], vec!["a, b"]]);
    }

    #[test]
    fn a_patch_that_changes_nothing_writes_no_file() {
        let dir = tree(&[("a.md", DOC)]);
        let composed = compose(
            dir.path(),
            &[text_patch("a.md", DOC, "behaviour", "behaviour")],
        );
        assert!(composed.is_empty(), "{composed:?}");
    }

    /// A refusal over one document is no evidence about another, so a correct
    /// fix elsewhere still lands.
    #[test]
    fn a_refusal_over_one_file_does_not_hold_back_another() {
        let bad = "---\nid: D-1\n---\n\n# A title\n\nThe `behaviour` flag.\n";
        let dir = tree(&[("a.md", DOC), ("b.md", bad)]);
        let composed = compose(
            dir.path(),
            &[
                text_patch("a.md", DOC, "behaviour", "behavior"),
                text_patch("b.md", bad, "behaviour", "behavior"),
            ],
        );
        assert_eq!(composed.files.len(), 1);
        assert_eq!(composed.files[0].path, "a.md");
        assert_eq!(composed.refused.len(), 1);
        assert_eq!(composed.refused[0].path(), "b.md");
    }

    /// A file whose front matter is a comment header (HW-DR-0149).
    const COMMENTED: &str = "-- ---\n-- id: D-4\n-- status: current\n-- status_since: 2026-07-01\n-- ---\n-- The behaviour of the query.\nSELECT 1;\n";

    /// A text patch never writes into a file that is not Markdown and opens
    /// with no `---` block: its text is code, and a Markdown scan of it would
    /// read a comment line as a sentence. A Markdown file with no block is
    /// still prose (HW-DR-0084), so the refusal is the extension and the
    /// block together.
    #[test]
    fn a_text_patch_into_a_comment_header_file_is_refused() {
        let dir = tree(&[("d.sql", COMMENTED)]);
        let composed = compose(
            dir.path(),
            &[text_patch("d.sql", COMMENTED, "behaviour", "behavior")],
        );
        assert!(composed.files.is_empty(), "{:?}", composed.files);
        assert!(
            matches!(&composed.refused[..], [Refused::NotMarkdown { path }] if path == "d.sql"),
            "{:?}",
            composed.refused
        );
        assert_eq!(
            std::fs::read_to_string(dir.path().join("d.sql")).expect("reads"),
            COMMENTED
        );

        let prose = "The behaviour of a check.\n";
        let dir = tree(&[("README.md", prose)]);
        let composed = compose(
            dir.path(),
            &[text_patch("README.md", prose, "behaviour", "behavior")],
        );
        assert!(composed.refused.is_empty(), "{:?}", composed.refused);
        assert_eq!(composed.files[0].text, "The behavior of a check.\n");
    }

    /// A facet patch already refuses a file that opens with no `---` block,
    /// so it never writes into a comment header either.
    #[test]
    fn a_facet_patch_into_a_comment_header_file_is_refused() {
        let dir = tree(&[("d.sql", COMMENTED)]);
        let composed = compose(
            dir.path(),
            &[facets(
                "d.sql",
                ("current", "superseded"),
                ("2026-07-01", "2026-08-05"),
            )],
        );
        assert!(composed.files.is_empty(), "{:?}", composed.files);
        assert!(
            matches!(&composed.refused[..], [Refused::FacetUnwritable { .. }]),
            "{:?}",
            composed.refused
        );
    }

    const RETIRED: &str = "---\nid: D-3\nstatus: current\nstatus_since: 2026-07-01\nsummary: a target\n---\n\n# Three\n\nWords.\n";

    fn facets(path: &str, state: (&str, &str), since: (&str, &str)) -> Patch {
        Patch::Facets {
            path: path.to_string(),
            set: vec![
                (
                    "status".to_string(),
                    state.0.to_string(),
                    state.1.to_string(),
                ),
                (
                    "status_since".to_string(),
                    since.0.to_string(),
                    since.1.to_string(),
                ),
            ],
        }
    }

    /// A state and its stamp land together, and nothing else in the file
    /// moves (#1198).
    #[test]
    fn a_state_and_its_stamp_land_together() {
        let dir = tree(&[("c.md", RETIRED)]);
        let composed = compose(
            dir.path(),
            &[facets(
                "c.md",
                ("current", "superseded"),
                ("2026-07-01", "2026-08-05"),
            )],
        );
        assert!(composed.refused.is_empty(), "{:?}", composed.refused);
        assert_eq!(composed.files[0].applied, 1);
        assert_eq!(
            composed.files[0].text,
            RETIRED
                .replace("status: current", "status: superseded")
                .replace("status_since: 2026-07-01", "status_since: 2026-08-05")
        );
    }

    /// The guard: one value the check read that no longer holds refuses the
    /// whole patch, so the state never lands without its stamp.
    #[test]
    fn a_facet_that_moved_refuses_both_writes() {
        let dir = tree(&[("c.md", RETIRED)]);
        let composed = compose(
            dir.path(),
            &[facets(
                "c.md",
                ("current", "superseded"),
                ("2026-06-30", "2026-08-05"),
            )],
        );
        assert!(composed.files.is_empty(), "{:?}", composed.files);
        assert_eq!(composed.refused.len(), 1);
        assert!(
            matches!(&composed.refused[0], Refused::FacetUnwritable { why, .. } if why.contains("status_since")),
            "{:?}",
            composed.refused
        );
    }

    /// A value whose line is not the whole value is refused rather than
    /// rewritten, because replacing the line would drop the rest of it.
    #[test]
    fn a_facet_line_that_carries_more_than_its_value_is_refused() {
        let source = RETIRED.replace("status: current", "status: current # held");
        let dir = tree(&[("c.md", source.as_str())]);
        let composed = compose(
            dir.path(),
            &[facets(
                "c.md",
                ("current", "superseded"),
                ("2026-07-01", "2026-08-05"),
            )],
        );
        assert!(composed.files.is_empty(), "{:?}", composed.files);
        assert_eq!(composed.refused.len(), 1, "{:?}", composed.refused);
    }

    /// Two successors of one target each offer a stamp. The first lands and
    /// the second is not applied, so one run writes one stamp.
    #[test]
    fn two_facet_patches_over_one_facet_write_it_once() {
        let dir = tree(&[("c.md", RETIRED)]);
        let composed = compose(
            dir.path(),
            &[
                facets(
                    "c.md",
                    ("current", "superseded"),
                    ("2026-07-01", "2026-08-05"),
                ),
                facets(
                    "c.md",
                    ("current", "superseded"),
                    ("2026-07-01", "2026-08-09"),
                ),
            ],
        );
        assert!(composed.refused.is_empty(), "{:?}", composed.refused);
        assert_eq!(composed.files[0].applied, 1);
        assert!(composed.files[0]
            .text
            .contains("status_since: 2026-08-05\n"));
    }

    fn relocate_patch(key: &str, ids: &[&str]) -> Patch {
        Patch::Relocate {
            path: "r.md".to_string(),
            key: key.to_string(),
            ids: ids.iter().map(|id| id.to_string()).collect(),
        }
    }

    /// A block sequence at the key's own indentation is the key's value, and
    /// the deletion takes every item of it and the key after it stays (#1639).
    #[test]
    fn a_relocation_takes_a_block_sequence_and_leaves_the_next_key() {
        let source = "---\nid: D-4\nconflicts_with:\n- D-1\n- D-2\nsummary: four\n---\n\n# Four\n";
        let dir = tree(&[("r.md", source)]);
        let composed = compose(
            dir.path(),
            &[relocate_patch("conflicts_with", &["D-1", "D-2"])],
        );
        assert!(composed.refused.is_empty(), "{:?}", composed.refused);
        assert_eq!(
            composed.files[0].text,
            "---\nid: D-4\nsummary: four\nrelations:\n  conflicts_with:\n    - D-1\n    - D-2\n---\n\n# Four\n"
        );
        assert_eq!(composed.files[0].applied, 3);
    }

    /// The guard: a key that no longer reads as the identifiers the check read
    /// is refused, and nothing in the file is written.
    #[test]
    fn a_relocation_whose_key_moved_is_refused_with_nothing_written() {
        let source = "---\nid: D-4\nconflicts_with: [D-1, D-3]\n---\n\n# Four\n";
        let dir = tree(&[("r.md", source)]);
        let composed = compose(
            dir.path(),
            &[relocate_patch("conflicts_with", &["D-1", "D-2"])],
        );
        assert!(composed.files.is_empty(), "{:?}", composed.files);
        assert!(
            matches!(&composed.refused[0], Refused::KeyUnmovable { why, .. } if why.contains("does not read as")),
            "{:?}",
            composed.refused
        );
    }

    /// A key name that is the prefix of another key is not that key: the
    /// deletion finds the line that opens with the whole name, a colon and a
    /// space or the end of the line. `conflicts_with:x` is one plain key.
    #[test]
    fn a_relocation_does_not_take_a_key_whose_name_it_prefixes() {
        let source =
            "---\nid: D-4\nconflicts_with_note: kept\nconflicts_with:x: kept\nconflicts_with: D-1\n---\n\n# Four\n";
        let dir = tree(&[("r.md", source)]);
        let composed = compose(dir.path(), &[relocate_patch("conflicts_with", &["D-1"])]);
        assert!(composed.refused.is_empty(), "{:?}", composed.refused);
        assert!(
            composed.files[0]
                .text
                .contains("conflicts_with_note: kept\nconflicts_with:x: kept\n")
                && !composed.files[0].text.contains("\nconflicts_with: D-1"),
            "{}",
            composed.files[0].text
        );
    }

    /// A file with CRLF line ends would come back from the line rewrite with
    /// LF ends in its body, which is a body that moved. The read-back of the
    /// body refuses it, and nothing is written.
    #[test]
    fn a_relocation_that_would_move_the_body_is_refused() {
        let source = "---\r\nid: D-4\r\nconflicts_with: D-1\r\n---\r\n\r\n# Four\r\n";
        let dir = tree(&[("r.md", source)]);
        let composed = compose(dir.path(), &[relocate_patch("conflicts_with", &["D-1"])]);
        assert!(composed.files.is_empty(), "{:?}", composed.files);
        assert!(
            matches!(&composed.refused[0], Refused::KeyUnmovable { why, .. } if why.contains("after the front matter")),
            "{:?}",
            composed.refused
        );
    }

    /// A comment line after the value is not part of it, so the deletion
    /// stops there, and the read-back holds every scalar but the key's.
    #[test]
    fn a_relocation_keeps_a_comment_after_the_value() {
        let source =
            "---\nid: D-4\nconflicts_with:\n  - D-1\n# a note\nsummary: four\n---\n\n# Four\n";
        let dir = tree(&[("r.md", source)]);
        let composed = compose(dir.path(), &[relocate_patch("conflicts_with", &["D-1"])]);
        assert!(composed.refused.is_empty(), "{:?}", composed.refused);
        assert!(
            composed.files[0].text.contains("# a note\nsummary: four\n"),
            "{}",
            composed.files[0].text
        );
    }

    fn remove_patch(path: &str, key: &str, expect: &str) -> Patch {
        Patch::Remove {
            path: path.to_string(),
            key: key.to_string(),
            expect: expect.to_string(),
        }
    }

    const RESTATED: &str = "---\nid: D-5\ncontext: billing\nsummary: five\n---\n\n# Five\n\nThe organisation reads it.\n";

    /// A restated value goes with its line, and every other byte stays.
    #[test]
    fn a_removal_takes_the_line_and_nothing_else() {
        let dir = tree(&[("r.md", RESTATED)]);
        let composed = compose(dir.path(), &[remove_patch("r.md", "context", "billing")]);
        assert!(composed.refused.is_empty(), "{:?}", composed.refused);
        assert_eq!(composed.files[0].applied, 1);
        assert_eq!(
            composed.files[0].text,
            RESTATED.replace("context: billing\n", "")
        );
    }

    /// A CRLF file keeps every CRLF, in the front matter and in the body.
    #[test]
    fn a_removal_keeps_every_crlf() {
        let source = RESTATED.replace('\n', "\r\n");
        let dir = tree(&[("r.md", source.as_str())]);
        let composed = compose(dir.path(), &[remove_patch("r.md", "context", "billing")]);
        assert!(composed.refused.is_empty(), "{:?}", composed.refused);
        assert_eq!(
            composed.files[0].text,
            source.replace("context: billing\r\n", "")
        );
    }

    /// A comment after the value stays as a line of its own, with the line
    /// end it had, and a text patch over the body of the same file lands with
    /// it: a British spelling and a commented restated facet, both written.
    #[test]
    fn a_removal_keeps_a_comment_and_lands_beside_a_text_patch() {
        let source = RESTATED
            .replace("context: billing\n", "context: billing   # pinned\n")
            .replace('\n', "\r\n");
        let dir = tree(&[("r.md", source.as_str())]);
        let composed = compose(
            dir.path(),
            &[
                text_patch("r.md", &source, "organisation", "organization"),
                remove_patch("r.md", "context", "billing"),
            ],
        );
        assert!(composed.refused.is_empty(), "{:?}", composed.refused);
        assert_eq!(composed.files[0].applied, 2);
        assert_eq!(
            composed.files[0].text,
            source
                .replace("context: billing   # pinned\r\n", "# pinned\r\n")
                .replace("organisation", "organization")
        );
    }

    /// An empty list and a key with no value go with their line, and every
    /// other byte stays: each CRLF, a comment after the value, and a byte
    /// order mark before the block (#2353).
    #[test]
    fn a_removal_takes_an_empty_list_and_a_key_with_no_value() {
        for (line, expect, kept) in [
            ("context: []", "[]", ""),
            ("context: [ \t ]", "[]", ""),
            ("context: [] # why", "[]", "# why\n"),
            ("context : []", "[]", ""),
            ("context : billing", "billing", ""),
            ("context: billing", "billing", ""),
            ("context:", "~", ""),
            ("context: \t", "~", ""),
            ("context: # why", "~", "# why\n"),
            ("context:\t# why", "~", "# why\n"),
            ("context:\n\n# why", "~", "\n# why\n"),
            ("context: ~", "~", ""),
            ("context: null # why", "null", "# why\n"),
        ] {
            for (mark, end) in [("", "\n"), ("", "\r\n"), ("\u{feff}", "\n")] {
                let bytes = |text: &str| format!("{mark}{}", text.replace('\n', end));
                let source = bytes(&RESTATED.replace("context: billing", line));
                let dir = tree(&[("r.md", source.as_str())]);
                let composed = compose(dir.path(), &[remove_patch("r.md", "context", expect)]);
                assert!(
                    composed.refused.is_empty(),
                    "{source:?}: {:?}",
                    composed.refused
                );
                assert_eq!(
                    composed.files[0].text,
                    bytes(&RESTATED.replace("context: billing\n", kept)),
                    "{source:?}"
                );
            }
        }
    }

    /// The guard for an empty value: a list that gained an item, an empty
    /// list where the check read another value, and a list whose brackets
    /// are on two lines are each a refusal with nothing written.
    #[test]
    fn a_removal_of_an_empty_value_that_is_not_empty_now_is_refused() {
        for (line, expect, reason) in [
            ("context: [X]", "[]", "as a sequence"),
            ("context: [null]", "[]", "as a sequence"),
            ("context:\n  - X", "[]", "as a sequence"),
            ("context: [\n  ]", "[]", "runs past the line"),
            ("context: {}", "[]", "as a mapping"),
            ("context: []", "billing", "reads `[]`"),
            ("context: []", "~", "reads `[]`"),
            ("context: X", "~", "reads `X`"),
            ("context:\n  X", "~", "reads `X`"),
            ("context:\n  ~", "~", "runs past the line"),
            ("context: null", "~", "reads `null`"),
        ] {
            let source = RESTATED.replace("context: billing", line);
            let dir = tree(&[("r.md", source.as_str())]);
            let composed = compose(dir.path(), &[remove_patch("r.md", "context", expect)]);
            assert!(composed.files.is_empty(), "{line:?}: {:?}", composed.files);
            assert!(
                matches!(
                    composed.refused.as_slice(),
                    [Refused::KeyUnremovable { why, .. }] if why.contains(reason)
                ),
                "{line:?}: {:?}",
                composed.refused
            );
        }
    }

    /// A quoted value reads as its text, and its line goes.
    #[test]
    fn a_removal_takes_a_quoted_value() {
        for quoted in ["\"billing\"", "'billing'"] {
            let source = RESTATED.replace("context: billing", &format!("context: {quoted}"));
            let dir = tree(&[("r.md", source.as_str())]);
            let composed = compose(dir.path(), &[remove_patch("r.md", "context", "billing")]);
            assert!(
                composed.refused.is_empty(),
                "{quoted}: {:?}",
                composed.refused
            );
            assert_eq!(
                composed.files[0].text,
                RESTATED.replace("context: billing\n", "")
            );
        }
    }

    /// The guard: a value that moved since the check, a value that runs past
    /// its line, a value with escapes, and bytes after the value that are not
    /// a comment are each a refusal with nothing written.
    #[test]
    fn a_removal_whose_line_is_not_the_value_alone_is_refused() {
        for (label, line) in [
            ("moved", "context: shipping\n"),
            ("folded", "context: >\n  billing\n"),
            ("escaped", "context: \"bil\\u006cing\"\n"),
            ("trailing", "context: \"billing\" x\n"),
            ("flow", "context: {a: billing}\n"),
            ("glued", "context: \"billing\"x\n"),
            ("glued-single", "context: 'billing'x\n"),
        ] {
            let source = RESTATED.replace("context: billing\n", line);
            let dir = tree(&[("r.md", source.as_str())]);
            let composed = compose(dir.path(), &[remove_patch("r.md", "context", "billing")]);
            assert!(composed.files.is_empty(), "{label}: {:?}", composed.files);
            assert!(
                matches!(
                    composed.refused.as_slice(),
                    [Refused::KeyUnremovable { .. }]
                ),
                "{label}: {:?}",
                composed.refused
            );
        }
    }

    /// A key that a facet write of this run names is not removed, and the
    /// facet write lands. Otherwise the removal reads the written value,
    /// refuses, and takes the facet write down with it.
    #[test]
    fn a_removal_of_a_key_a_facet_write_names_is_skipped() {
        let dir = tree(&[("c.md", RETIRED)]);
        let composed = compose(
            dir.path(),
            &[
                facets(
                    "c.md",
                    ("current", "superseded"),
                    ("2026-07-01", "2026-08-05"),
                ),
                remove_patch("c.md", "status", "current"),
            ],
        );
        assert!(composed.refused.is_empty(), "{:?}", composed.refused);
        assert_eq!(composed.files[0].applied, 1);
        assert!(
            composed.files[0].text.contains("status: superseded\n"),
            "{}",
            composed.files[0].text
        );
    }

    /// The second reading of the key's line refuses every line that is not
    /// the value alone and a comment, on its own terms. The parser refuses a
    /// glued quote before the writer reads it, so this holds the reading
    /// directly.
    #[test]
    fn the_line_of_a_removed_key_is_the_value_and_a_comment_or_a_refusal() {
        assert_eq!(
            comment_after("context: billing", "context", "billing"),
            Ok("")
        );
        assert_eq!(
            comment_after("context: 'billing'  # pinned", "context", "billing"),
            Ok("# pinned")
        );
        for line in [
            "context: \"billing\"x",
            "context: 'billing' x",
            "context: \"billing",
            "context: shipping",
            "contexts: billing",
        ] {
            assert!(
                comment_after(line, "context", "billing").is_err(),
                "{line} was taken as the value alone"
            );
        }
        // The parse refuses a list with an item first, so this holds the
        // reading of the line on its own: only closed, empty brackets are `[]`.
        assert_eq!(comment_after("context: [ ]", "context", "[]"), Ok(""));
        for line in ["context: [X]", "context: [", "context: [] x"] {
            assert!(
                comment_after(line, "context", "[]").is_err(),
                "{line} was taken as an empty list"
            );
        }
    }

    /// The read-back refuses a result that lost another scalar, or that moved
    /// a byte of the body, and takes the result that lost the key alone.
    #[test]
    fn a_removal_reads_back_as_the_source_minus_the_key_or_refuses() {
        let parsed = headwater_doc::parse(RESTATED).expect("the fixture parses");
        let minus = RESTATED.replace("context: billing\n", "");
        assert_eq!(
            reads_back_without(RESTATED, &parsed, &minus, "context"),
            Ok(())
        );
        let lost = minus.replace("summary: five\n", "");
        assert!(reads_back_without(RESTATED, &parsed, &lost, "context").is_err());
        let changed = minus.replace("summary: five", "summary: six");
        assert!(reads_back_without(RESTATED, &parsed, &changed, "context").is_err());
        let body = minus.replace("# Five", "# Six");
        assert!(reads_back_without(RESTATED, &parsed, &body, "context").is_err());
    }

    /// A file with no `---` block is refused by name.
    #[test]
    fn a_removal_from_a_file_with_no_front_matter_is_refused() {
        let source = "# ---\n# context: billing\n# ---\nFeature: x\n";
        let dir = tree(&[("r.feature", source)]);
        let composed = compose(
            dir.path(),
            &[remove_patch("r.feature", "context", "billing")],
        );
        assert!(composed.files.is_empty(), "{:?}", composed.files);
        assert_eq!(composed.refused.len(), 1, "{:?}", composed.refused);
    }

    /// A destination patch over the range `span` names in `source`.
    fn destination(path: &str, source: &str, span: &str, from: &str, to: &str) -> Patch {
        let at = source.find(span).expect("the span is in the source");
        Patch::Destination {
            path: path.to_string(),
            start: at,
            end: at + span.len(),
            from: from.to_string(),
            to: to.to_string(),
            claims: vec![CLAIM.to_string()],
        }
    }

    const CLAIM: &str = ".headwater/ids/decision_id/D-1";

    fn with_claim(dir: &tempdir::Dir, text: &str) {
        let at = dir.path().join(CLAIM);
        std::fs::create_dir_all(at.parent().expect("a parent")).expect("the store");
        std::fs::write(at, text).expect("the claim");
    }

    fn repoint_patch(from: &str, to: &str) -> Patch {
        Patch::Repoint {
            path: CLAIM.to_string(),
            from: from.to_string(),
            to: to.to_string(),
        }
    }

    const CITING: &str = "---\nid: D-2\n---\n\n# Two\n\nSee [0001-one.md](0001-one.md), [one](<0001-one.md> \"t\"), [one][r] and [again][r].\n\n[r]: 0001-one.md#x\n";

    /// Each destination lands in the form its author wrote it: the inline
    /// one after `](` and not at the link text that spells the same path, the
    /// angled one inside its brackets, and the definition that two links
    /// share once. No other byte moves (#2383).
    #[test]
    fn a_destination_lands_in_each_form_and_nothing_else_moves() {
        let dir = tree(&[("a.md", CITING)]);
        let patches = [
            destination(
                "a.md",
                CITING,
                "[0001-one.md](0001-one.md)",
                "0001-one.md",
                "old/0001-one.md",
            ),
            destination(
                "a.md",
                CITING,
                "[one](<0001-one.md> \"t\")",
                "0001-one.md",
                "old/0001-one.md",
            ),
            destination(
                "a.md",
                CITING,
                "[r]: 0001-one.md#x",
                "0001-one.md#x",
                "old/0001-one.md#x",
            ),
            destination(
                "a.md",
                CITING,
                "[r]: 0001-one.md#x",
                "0001-one.md#x",
                "old/0001-one.md#x",
            ),
        ];
        let composed = compose(dir.path(), &patches);
        assert!(composed.refused.is_empty(), "{:?}", composed.refused);
        assert_eq!(
            composed.files[0].text,
            CITING
                .replace("](0001-one.md)", "](old/0001-one.md)")
                .replace("](<0001-one.md>", "](<old/0001-one.md>")
                .replace("[r]: 0001-one.md#x", "[r]: old/0001-one.md#x")
        );
    }

    /// A CRLF file keeps every CRLF, and a destination that the range no
    /// longer holds, or holds twice, is refused with nothing written.
    #[test]
    fn a_destination_keeps_crlf_and_refuses_a_range_that_moved() {
        let source = CITING.replace('\n', "\r\n");
        let dir = tree(&[("a.md", &source)]);
        let composed = compose(
            dir.path(),
            &[destination(
                "a.md",
                &source,
                "[r]: 0001-one.md#x",
                "0001-one.md#x",
                "old/0001-one.md#x",
            )],
        );
        assert!(composed.refused.is_empty(), "{:?}", composed.refused);
        assert_eq!(
            composed.files[0].text,
            source.replace("[r]: 0001-one.md#x", "[r]: old/0001-one.md#x")
        );
        assert_eq!(
            composed.files[0].text.matches("\r\n").count(),
            source.matches("\r\n").count()
        );

        let moved = destination(
            "a.md",
            CITING,
            "[0001-one.md](0001-one.md)",
            "0002-two.md",
            "old/0002-two.md",
        );
        let twice = Patch::Destination {
            path: "a.md".to_string(),
            start: CITING.find("See").expect("the paragraph"),
            end: CITING.find("[r]:").expect("the definition"),
            from: "0001-one.md".to_string(),
            to: "old/0001-one.md".to_string(),
            claims: Vec::new(),
        };
        for patch in [moved, twice] {
            let dir = tree(&[("a.md", CITING)]);
            let composed = compose(dir.path(), &[patch]);
            assert!(composed.files.is_empty(), "{:?}", composed.files);
            assert!(
                matches!(composed.refused[..], [Refused::Moved { .. }]),
                "{:?}",
                composed.refused
            );
        }
    }

    /// A destination is the whole of what the link writes, so a path that
    /// only starts with `from` is a different file and is refused at guard 2,
    /// before any later reading of the result.
    #[test]
    fn a_destination_that_only_starts_with_the_old_path_is_refused() {
        for source in [
            "# T\n\nSee [x](0001-one.mdx).\n",
            "# T\n\nSee [x](0001-one.md.bak \"t\").\n",
        ] {
            let dir = tree(&[("a.md", source)]);
            let span = &source
                [source.find("[x]").expect("the link")..source.rfind(')').expect("the close") + 1];
            let composed = compose(
                dir.path(),
                &[destination(
                    "a.md",
                    source,
                    span,
                    "0001-one.md",
                    "old/0001-one.md",
                )],
            );
            assert!(composed.files.is_empty(), "{:?}", composed.files);
            assert!(
                matches!(composed.refused[..], [Refused::Moved { .. }]),
                "{source:?} {:?}",
                composed.refused
            );
        }
    }

    /// A re-point is a compare-and-swap. It lands where the claim holds the
    /// one line the check read, and keeps its line end. It refuses a claim
    /// that holds another path, two lines, or that is a symbolic link.
    #[test]
    fn a_repoint_swaps_only_the_line_it_read() {
        for (held, written) in [
            ("docs/0001-one.md\n", "docs/old/0001-one.md\n"),
            ("docs/0001-one.md\r\n", "docs/old/0001-one.md\r\n"),
        ] {
            let dir = tree(&[]);
            with_claim(&dir, held);
            let composed = compose(
                dir.path(),
                &[repoint_patch("docs/0001-one.md", "docs/old/0001-one.md")],
            );
            assert!(composed.refused.is_empty(), "{:?}", composed.refused);
            assert_eq!(composed.files[0].path, CLAIM);
            assert_eq!(composed.files[0].text, written);
            assert!(composed.created.is_empty());
        }
        for held in [
            "docs/other.md\n",
            "docs/0001-one.md\ndocs/two.md\n",
            "docs/0001-one.md.bak\n",
        ] {
            let dir = tree(&[]);
            with_claim(&dir, held);
            let composed = compose(
                dir.path(),
                &[repoint_patch("docs/0001-one.md", "docs/old/0001-one.md")],
            );
            assert!(composed.files.is_empty(), "{held:?}");
            assert!(
                matches!(composed.refused[..], [Refused::ClaimUnrepointable { .. }]),
                "{held:?} {:?}",
                composed.refused
            );
        }
        #[cfg(unix)]
        {
            let dir = tree(&[("target", "docs/0001-one.md\n")]);
            let at = dir.path().join(CLAIM);
            std::fs::create_dir_all(at.parent().expect("a parent")).expect("the store");
            std::os::unix::fs::symlink(dir.path().join("target"), &at).expect("the link");
            let composed = compose(
                dir.path(),
                &[repoint_patch("docs/0001-one.md", "docs/old/0001-one.md")],
            );
            assert!(composed.files.is_empty());
            assert!(matches!(
                composed.refused[..],
                [Refused::ClaimUnrepointable { .. }]
            ));
        }
    }

    /// A claim waits for its links: a re-point is dropped, with a line that
    /// says why, where a destination that rests on its claim was refused or
    /// held back. With neither, it lands beside the link.
    #[test]
    fn a_claim_waits_for_a_link_that_did_not_land() {
        let link = destination(
            "a.md",
            CITING,
            "[0001-one.md](0001-one.md)",
            "0001-one.md",
            "old/0001-one.md",
        );
        let repoint = repoint_patch("docs/0001-one.md", "docs/old/0001-one.md");

        let dir = tree(&[("a.md", CITING)]);
        with_claim(&dir, "docs/0001-one.md\n");
        let landed = compose(dir.path(), &[link.clone(), repoint.clone()]);
        assert!(
            landed.refused.is_empty() && landed.waiting.is_empty(),
            "{landed:?}"
        );
        assert_eq!(landed.files.len(), 2, "{:?}", landed.files);

        let held = compose_holding(
            dir.path(),
            std::slice::from_ref(&repoint),
            std::slice::from_ref(&link),
            &[],
        );
        assert!(held.files.is_empty(), "{:?}", held.files);
        assert_eq!(held.waiting.len(), 1);
        assert!(
            held.waiting[0].contains("the link `0001-one.md` in a.md")
                && held.waiting[0].contains("held back by `--path`"),
            "{:?}",
            held.waiting
        );

        // A link with no patch at all, which names its claim and no other.
        let dead = |claim: &str| Unpatched {
            path: "a.md".to_string(),
            line: 7,
            destination: "0001-one.md?plain=1".to_string(),
            claims: vec![claim.to_string()],
        };
        let person = compose_holding(
            dir.path(),
            std::slice::from_ref(&repoint),
            &[],
            &[dead(CLAIM)],
        );
        assert!(person.files.is_empty(), "{:?}", person.files);
        let [line] = &person.waiting[..] else {
            panic!("one line for the link: {:?}", person.waiting);
        };
        assert!(
            line.contains("`0001-one.md?plain=1` at a.md:7")
                && line.contains(CLAIM)
                && line.contains("by hand"),
            "{line}"
        );
        // Two such links are two lines, because a person repairs each one.
        let mut second = dead(CLAIM);
        second.line = 9;
        let both = compose_holding(
            dir.path(),
            std::slice::from_ref(&repoint),
            &[],
            &[dead(CLAIM), second],
        );
        let [one, two] = &both.waiting[..] else {
            panic!("one line for each link: {:?}", both.waiting);
        };
        assert!(one.contains("a.md:7") && two.contains("a.md:9"), "{both:?}");
        let other = compose_holding(
            dir.path(),
            std::slice::from_ref(&repoint),
            &[],
            &[dead(".headwater/ids/decision_id/DR-9")],
        );
        assert_eq!(other.files.len(), 1, "{other:?}");
        assert!(other.waiting.is_empty(), "{:?}", other.waiting);

        let dir = tree(&[(
            "a.md",
            "---\nid: D-2\n---\n\n# Two\n\nNothing links here.\n",
        )]);
        with_claim(&dir, "docs/0001-one.md\n");
        let refused = compose(dir.path(), &[link, repoint]);
        assert_eq!(refused.refused.len(), 1, "{:?}", refused.refused);
        assert!(refused.files.is_empty(), "{:?}", refused.files);
        assert!(
            refused.waiting[0].contains("was refused"),
            "{:?}",
            refused.waiting
        );
    }

    /// A directory that cleans itself up, so no fixture leaves a tree behind.
    mod tempdir {
        use std::path::{Path, PathBuf};
        use std::sync::atomic::{AtomicUsize, Ordering};

        /// One name per call, because these tests run in parallel and a name
        /// built from a thread identity is reused when a thread ends.
        static NEXT: AtomicUsize = AtomicUsize::new(0);

        pub(super) struct Dir(PathBuf);

        impl Dir {
            pub(super) fn with(files: &[(&str, &str)]) -> Dir {
                let root = std::env::temp_dir().join(format!(
                    "headwater-fix-{}-{}",
                    std::process::id(),
                    NEXT.fetch_add(1, Ordering::Relaxed)
                ));
                let _ = std::fs::remove_dir_all(&root);
                std::fs::create_dir_all(&root).expect("a scratch directory");
                for (path, text) in files {
                    std::fs::write(root.join(path), text).expect("a fixture file");
                }
                Dir(root)
            }

            pub(super) fn path(&self) -> &Path {
                &self.0
            }
        }

        impl Drop for Dir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
    }
}
