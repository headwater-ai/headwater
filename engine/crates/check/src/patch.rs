// SPDX-License-Identifier: Apache-2.0
//! The patch a check offers beside its finding.
//!
//! [The check layer](../../../../docs/spec/check-layer.md#fixability): "A check may
//! return a patch alongside a finding… A fix is offered only when it is
//! **mechanical and total** — one correct outcome, derivable without judgment."
//! This module is that patch, and [`crate::Finding::fixable`] reads it rather
//! than carrying a second opinion beside it.
//!
//! # The flag this type replaced, and the obligation that asked for it
//!
//! [HW-OBL-0087](../../../../docs/obligations/0087-fixable-has-two-readings-inside-one-engine.md)
//! records that `fixable` carried two readings at once. One says the defect has
//! a mechanical remedy, and the other says the engine will apply it. The record
//! says where they meet: "`check --fix` is where the two meet, and until it
//! exists a reader of the report cannot tell which sense a `fixable` flag
//! carries."
//!
//! The ruling is the second reading, and it is the presence of this value that
//! carries it. A finding is fixable when a patch rides with it and never
//! otherwise, so no report can claim a capability that no code path has. A
//! defect whose remedy is mechanical and that this engine does not write is an
//! **error** by severity and carries remediation prose, which is where
//! `CLAUDE.md` already puts the first reading.
//!
//! # Eight shapes, and only the first and the last edit prose
//!
//! [`Patch::Text`] replaces a byte range of one file. [`Patch::Half`] declares
//! one edge half in a document's front matter, and the writer for it is
//! `headwater_scaffold::write::splice` rather than anything here. Two writers
//! into one `relations:` block would disagree the first time a document nested
//! differently, and the splice already carries the read-back guard that makes a
//! wrong guess a refusal.
//!
//! [`Patch::Create`] makes a file that does not exist. It is one of the two
//! shapes that touch no document: the file it writes is a claim of
//! [`crate::claim`]'s store, which holds no prose. **Its writer opens with
//! create-new semantics and refuses an occupied path**, and that is a bar
//! rather than a convenience. A claim file is the only record of which
//! document minted an identifier, the tree does not hold it, and no rule
//! repairs a claim that was overwritten. So a fixer that truncated one would
//! destroy a fact a person cannot reconstruct, which is a worse failure than
//! any wrong report this module can produce.
//!
//! [`Patch::Repoint`] is the one exception to that, and the owner ruled it
//! (#2383, recorded in HW-DR-0054). It replaces the path a claim holds with
//! the path of its one holder, only after a folder move that
//! [`crate::moved`] proves, and only where the claim still holds the old
//! path. Its writer is a compare-and-swap: it refuses a claim that is not a
//! regular file of exactly one line reading `from`. So the fact it replaces
//! is the fact the check read, and it never creates, empties or deletes a
//! claim.
//!
//! [`Patch::Facets`] rewrites the value of a scalar facet that a document
//! already declares, and it adds no key. It exists for
//! `lifecycle.state.not_set_by_edge`, whose fix is a state and its
//! state-entry date written together. Neither of the first two shapes can
//! carry that: a text patch is refused inside the front-matter block, and a
//! half writes only under `relations:`.
//!
//! [`Patch::Relocate`] deletes a top-level key and writes its entries as
//! halves under `relations:`, for a relation that an author wrote outside the
//! block. It is the first writer that removes a key from front matter, which
//! is the first step of
//! [HW-OBL-0103](../../../../docs/obligations/0103-the-front-matter-half-of-a-patch-has-no-writer.md).
//!
//! [`Patch::Remove`] deletes a top-level key that holds a scalar or an empty
//! list and writes nothing in its place. It exists for a restated bound facet,
//! whose value the folder already supplies (HW-DR-0139), and it is the second
//! step of HW-OBL-0103. Its second customer is a relation key outside the
//! block whose value names no target (#2353).
//!
//! [`Patch::Destination`] rewrites the destination of one prose link, for a
//! link that a folder move killed. The check has no source bytes, so it names
//! the range the destination is written in and the destination it read, and
//! the writer finds it there.
//!
//! # Nothing here writes, and nothing here reads a file
//!
//! A check receives one document through [`crate::scope::DocumentView`] and no
//! filesystem. So a patch states an offset and **what the check believes lies
//! at it**, and the applier holds the belief against the bytes before it moves
//! one. `expect` is that statement. It is the first of the three guards
//! `headwater_scaffold::fix` runs.

use headwater_doc::body::{Body, Link, LinkForm, Ownership, Run};
use headwater_doc::Sentence;

/// One mechanical correction, as a check states it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Patch {
    /// Replace `start..end` of `path` with `replacement`.
    ///
    /// Byte offsets into the file, from the spans the parser kept. `expect` is
    /// the text the check read at that range, and the applier refuses when the
    /// bytes disagree.
    Text {
        path: String,
        start: usize,
        end: usize,
        expect: String,
        replacement: String,
    },
    /// Declare `relation: id` under `relations:` in `path`, with `attributes`
    /// beside it.
    ///
    /// No offset, because the far document's shape decides where the half goes
    /// and `headwater_scaffold::write::splice` is the one thing that knows.
    /// The splice replaces an entry that already names `id` rather than
    /// appending a second one, and it reads the result back and refuses where
    /// the entry does not hold every attribute it was given. So a patch that
    /// records an attribute on an edge that exists, which is what
    /// [`crate::suspect`] offers for `verified_revision`, is this shape and
    /// needs no writer of its own. An empty list is the bare reference form.
    ///
    /// `members` is `Some` where the target is a list of patterns: the members
    /// as the author wrote them, in the author's order, and `id` is then only
    /// their join by `, ` for a reader, which nothing can split again. The
    /// splice matches and writes the list member for member and never reads
    /// `id` for it (#2016). `None` is a scalar target, which every half but a
    /// stamp on a list is.
    Half {
        path: String,
        relation: String,
        id: String,
        members: Option<Vec<String>>,
        attributes: Vec<(String, String)>,
    },
    /// Make `path`, holding `contents`, where no file stands.
    ///
    /// No offset and no `expect`, because there is nothing to hold a belief
    /// against: the belief is that the path is free, and the create-new syscall
    /// is what answers it. An occupied path is a refusal and never an
    /// overwrite. See the module comment.
    Create { path: String, contents: String },
    /// Rewrite top-level scalar facets in the front matter of `path`, each
    /// as `(facet, expect, value)`.
    ///
    /// No offset, for [`Patch::Half`]'s reason: the front matter is a
    /// writer's own, and `headwater_scaffold::fix` finds the key. `expect`
    /// is the value the check read for that facet, and the applier refuses
    /// the whole patch where any one of them no longer holds. The writes land
    /// together or none of them do, which is what a state and its
    /// state-entry date need: [the taxonomy model](../../../../docs/spec/taxonomy-model.md) calls a state change with no stamp a
    /// defect whatever caused it.
    Facets {
        path: String,
        set: Vec<(String, String, String)>,
    },
    /// Delete the top-level front-matter key `key` of `path`, and declare
    /// each of `ids` as a bare half of the relation `key` under `relations:`.
    ///
    /// No offset, for [`Patch::Half`]'s reason. `ids` is also the belief: the
    /// applier refuses where the key no longer reads as exactly these
    /// identifiers in this order. The deletion and the halves land together or
    /// none of them do, because a key deleted with no half written loses the
    /// edge the author meant, and a half written with the key left is the
    /// same edge stated twice. `crate::outside_block` offers it.
    Relocate {
        path: String,
        key: String,
        ids: Vec<String>,
    },
    /// Delete the top-level key `key` of `path`, whose value the check read as
    /// `expect`: the text of a scalar, or `[]` for an empty list.
    ///
    /// No offset, for [`Patch::Half`]'s reason. `expect` is the belief, and
    /// the applier refuses where the key no longer reads as that value. It
    /// exists for `shelf.placement_is_primary`, whose remedy for a restated
    /// bound facet is the deletion of one line that changes no resolved value
    /// (HW-DR-0139), and `relation.key.outside_block` offers it for a key that
    /// names no target. The writer cuts the bytes of that line out of the source
    /// and keeps every other byte, a CRLF line end included. A comment after
    /// the value is the author's and stays, on a line of its own.
    Remove {
        path: String,
        key: String,
        expect: String,
    },
    /// Replace the path the claim file `path` holds, `from`, with `to`.
    ///
    /// No offset: the file holds one line. `from` is the belief, and the
    /// applier refuses unless the entry is a regular file holding exactly
    /// that one line. It writes the same file and keeps a CRLF end where
    /// there was one. [`crate::claim::Stale`] offers it, and only after a
    /// folder move that [`crate::moved`] proves. See the module comment.
    Repoint {
        path: String,
        from: String,
        to: String,
    },
    /// Rewrite the destination of one prose link of `path` from `from` to
    /// `to`.
    ///
    /// `start..end` is the range the destination is written in: the whole
    /// link for an inline one, and the reference definition for a link that
    /// takes its destination from one. The applier finds `from` there, after
    /// `](` or `]:` and an optional `<`, and refuses unless it finds it
    /// exactly once. `claims` names each claim file whose move the new
    /// destination rests on, so that a claim does not move while a link that
    /// rests on it stays behind. [`crate::link_path`] offers it.
    Destination {
        path: String,
        start: usize,
        end: usize,
        from: String,
        to: String,
        claims: Vec<String>,
    },
}

impl Patch {
    /// The file this patch writes, which is not always the file the finding is
    /// reported against. A reciprocal half is owed by the document at the far
    /// end of the half that exists.
    pub fn path(&self) -> &str {
        match self {
            Patch::Text { path, .. } => path,
            Patch::Half { path, .. } => path,
            Patch::Create { path, .. } => path,
            Patch::Facets { path, .. } => path,
            Patch::Relocate { path, .. } => path,
            Patch::Remove { path, .. } => path,
            Patch::Repoint { path, .. } => path,
            Patch::Destination { path, .. } => path,
        }
    }
}

/// What bounds a word for the rule that reported it.
///
/// Three rules share [`substitution`] and each one finds its word by itself, so
/// each one names its own bound here. One bound for all of them sent the patch
/// into a longer word that the rule had passed over (#2899).
///
/// A bound can be stricter than its finder and never looser. The bound of a term
/// and of a spelling refuses a word that [`inside_an_apostrophe_word`] finds
/// inside a longer one, because `can` replaced by `may` would leave `may't`. The
/// finder of a term reads that function too. The finder of a spelling does not,
/// so `colour'd` is a finding with no patch (#2913).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WordBound {
    /// A retired term, which [`crate::voice::is_word`] bounds, so a hyphen is
    /// part of a word. `over_addresses` says that the rule read the text with
    /// each address in it and not with a space in place of one.
    Term { over_addresses: bool },
    /// A contraction. The rule reads a token between white space and drops each
    /// mark of it, so no letter, digit or apostrophe of the token is outside the
    /// word.
    Token,
    /// A spelling, which each character that is no letter and no digit ends.
    Word,
}

impl WordBound {
    /// Whether `word` is part of a longer one, by the characters outward from it
    /// on each side. It reads no further than the character that decides.
    fn joins(
        self,
        word: &str,
        before: impl Iterator<Item = char>,
        after: impl Iterator<Item = char>,
    ) -> bool {
        let is_word = match self {
            WordBound::Token => return in_token(before) || in_token(after),
            WordBound::Term { .. } => crate::voice::is_word,
            WordBound::Word => char::is_alphanumeric,
        };
        let (mut before, mut after) = (before.peekable(), after.peekable());
        before.peek().copied().is_some_and(is_word)
            || after.peek().copied().is_some_and(is_word)
            || inside_an_apostrophe_word(word, before, after)
    }
}

/// Whether a letter, a digit or an apostrophe comes before white space.
fn in_token(outward: impl Iterator<Item = char>) -> bool {
    outward
        .take_while(|c| !c.is_whitespace())
        .any(|c| c.is_alphanumeric() || is_apostrophe(c))
}

fn is_apostrophe(c: char) -> bool {
    matches!(c, '\'' | '\u{2019}')
}

/// The words that have no possessive and that the contraction check passes over
/// before `'s`, in lower case. They are not in
/// [`crate::language::S_CONTRACTIONS`], because each word there is an error of
/// that check, and these were never one (#2913).
const NO_POSSESSIVE: [&str; 7] = ["how", "where", "when", "why", "now", "then", "so"];

/// Whether an apostrophe beside `word` makes it part of a longer word, as in
/// `can't` and `o'clock`. `before` and `after` go outward from the word.
///
/// It does where a letter or a digit is on the far side of the apostrophe. A
/// possessive is the exception: `widget's` is the word and an ending. `let's` and
/// `where's` have that shape and are contractions, so the last word of `word`
/// decides, by [`crate::language::S_CONTRACTIONS`] and [`NO_POSSESSIVE`].
///
/// The finder of a retired term and the patch both read this function, so the two
/// agree on where a word ends (#2913).
pub(crate) fn inside_an_apostrophe_word(
    word: &str,
    mut before: impl Iterator<Item = char>,
    mut after: impl Iterator<Item = char>,
) -> bool {
    let beside = before.next();
    if beside.is_some_and(is_apostrophe) && before.next().is_some_and(char::is_alphanumeric) {
        return true;
    }
    if !after.next().is_some_and(is_apostrophe) {
        return false;
    }
    match after.next() {
        Some('s' | 'S') if !after.next().is_some_and(char::is_alphanumeric) => {
            // White space alone ends the last word. A compound, a file name or a
            // path is a name and has a possessive, whatever its last part is, as
            // in `know-how's` and `docs/how's`. An underscore before a term of one
            // word makes the term the end of such a name, as `now` is in
            // `acme_now's`.
            let last = word.rsplit(char::is_whitespace).next().unwrap_or(word);
            let ends_a_name = last.len() == word.len() && beside == Some('_');
            let last = last.to_lowercase();
            !ends_a_name
                && (crate::language::S_CONTRACTIONS.contains(&last.as_str())
                    || NO_POSSESSIVE.contains(&last.as_str()))
        }
        next => next.is_some_and(char::is_alphanumeric),
    }
}

/// The remediation of a finding that names a replacement.
///
/// `in_body` is false for a sentence of front matter. A finding in the body that
/// has no patch says so, whatever the cause is, because an author who reads
/// ``write `X` `` expects `--fix` to write it (#2913).
pub(crate) fn named_remediation(replacement: &str, in_body: bool, patch: Option<&Patch>) -> String {
    match (in_body, patch) {
        (false, _) => format!("write `{replacement}`{BY_HAND_IN_FRONT_MATTER}"),
        (true, Some(_)) => format!("write `{replacement}`"),
        (true, None) => {
            format!("write `{replacement}`, by hand: `--fix` makes no change here")
        }
    }
}

/// The clause that a remediation of front matter carries, so that a reader meets
/// the reason where the correction is asked for.
pub(crate) const BY_HAND_IN_FRONT_MATTER: &str =
    ", by hand: no patch of this engine edits front matter";

/// The patch for a substitution inside one sentence of authored prose.
///
/// This is the one place a prose rule turns a word into an offset. The rules
/// that share the shape are a contraction, a British spelling and a retired
/// term. Each one finds its word with its own reading of where a word ends, and
/// this function looks for the word again. So the caller passes that reading as
/// `bound`, and the two agree about which occurrence is meant only while the
/// bound agrees with the finder.
///
/// # What it refuses, and why each refusal is a `None` rather than a guess
///
/// The word is looked for in the **authored** runs that lie inside the
/// sentence, in the order the parser produced them, and an occurrence that
/// cuts one of [`headwater_doc::Sentence::addresses`] is passed over. An
/// occurrence cuts one when it overlaps it and does not hold the whole of it.
/// So a word gets a patch only in the prose, and a retired term that is itself
/// an address or a path gets one where it stands alone. No longer address or
/// path loses a byte (#2861, #2891).
///
/// A run that does not occupy as many bytes as it reads is skipped. A source
/// that writes an entity or a backslash escape holds more bytes than its text
/// does, so an offset inside such a run names a position the reader never sees.
/// This is the strongest test available here, because a check receives no
/// filesystem. `expect` carries the belief to the applier, which holds it
/// against the bytes before it moves one.
///
/// A code span and a quoted run are skipped for the reason
/// [authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md#what-a-lexical-rule-gets-wrong-and-where-posture-comes-from)
/// gives: neither is this author's prose, and a patch into one would rewrite
/// somebody else's words or a file name.
///
/// A word this function cannot place produces no patch, and the finding still
/// reports with its remediation prose. A finding with a wrong offset is the
/// failure this whole path exists to prevent, and a finding with no patch costs
/// one hand edit.
pub fn substitution(
    path: &str,
    body: &Body,
    sentence: &Sentence,
    word: &str,
    replacement: &str,
    bound: WordBound,
) -> Option<Patch> {
    if word.is_empty() || word == replacement {
        return None;
    }
    for block in &body.blocks {
        if block.quote_depth > 0 {
            continue;
        }
        for (index, run) in block.runs.iter().enumerate() {
            if run.ownership != Ownership::Authored {
                continue;
            }
            let (from, to) = (run.span.start.offset, run.span.end.offset);
            // The intersection, because one run holds every sentence of a
            // paragraph and a sentence is a window on it rather than a run of
            // its own.
            let low = from.max(sentence.span.start.offset);
            let high = to.min(sentence.span.end.offset);
            if low >= high {
                continue;
            }
            // The assumption stated and then tested, the way the splice tests
            // its indentation. An offset inside a run is a source offset only
            // when the run reads every byte that it spans.
            if to - from != run.text.len() {
                continue;
            }
            let cuts_address = |at: usize| {
                let (start, end) = (from + at, from + at + word.len());
                let addresses = &sentence.addresses;
                let next = addresses.partition_point(|address| address.end.offset <= start);
                addresses[next..]
                    .iter()
                    .take_while(|address| address.start.offset < end)
                    .any(|address| address.start.offset < start || end < address.end.offset)
            };
            let window = (low - from)..(high - from);
            let refused = |at: usize| {
                cuts_address(at)
                    || is_part_of_a_word(&block.runs, index, at, word, sentence, bound)
                    || is_in_a_label(&body.links, from + at)
            };
            let Some(at) = first_not_refused(&run.text, word, window, refused) else {
                continue;
            };
            return Some(Patch::Text {
                path: path.to_string(),
                start: from + at,
                end: from + at + word.len(),
                expect: word.to_string(),
                replacement: replacement.to_string(),
            });
        }
    }
    None
}

/// A replacement raised to the case the author wrote.
///
/// A lexicon holds its entries in lower case and a sentence opens in upper
/// case, so a substitution that wrote the entry as declared would put a
/// lower-case word at the head of the sentence it repaired. The case is only
/// ever raised: `I` stays `I` where the author wrote `i`, because a table entry
/// that opens in upper case opens that way for a reason of its own.
pub fn matching_case(written: &str, replacement: &str) -> String {
    let raised = written.chars().next().is_some_and(char::is_uppercase)
        && !replacement.starts_with(char::is_uppercase);
    if !raised {
        return replacement.to_string();
    }
    let mut characters = replacement.chars();
    match characters.next() {
        None => replacement.to_string(),
        Some(first) => first.to_uppercase().collect::<String>() + characters.as_str(),
    }
}

/// The first occurrence of `word` inside `window` that `refused` lets stand.
fn first_not_refused(
    text: &str,
    word: &str,
    window: std::ops::Range<usize>,
    refused: impl Fn(usize) -> bool,
) -> Option<usize> {
    if !text.is_char_boundary(window.start) || !text.is_char_boundary(window.end) {
        return None;
    }
    let mut from = window.start;
    while let Some(offset) = text.get(from..window.end)?.find(word) {
        let at = from + offset;
        if !refused(at) {
            return Some(at);
        }
        from = at + word.len();
    }
    None
}

/// Whether the source offset `at` is in the text of a link or an image that has
/// no label of its own, as in `[widget's]` and `[widget's][]`.
///
/// That text is the label too, so a change to it breaks the link. The writer
/// reads that back and refuses every patch of the file (#2913).
///
/// `links` is in the order of the starts, and a label holds no bracket and so no
/// link. So only the last one that starts at or before `at` can be such a link
/// around it.
fn is_in_a_label(links: &[Link], at: usize) -> bool {
    let next = links.partition_point(|link| link.span.start.offset <= at);
    links[..next].last().is_some_and(|link| {
        at < link.span.end.offset && matches!(link.form, LinkForm::Collapsed | LinkForm::Shortcut)
    })
}

/// Whether the `word` at byte `at` of `runs[index]` is part of a longer one.
///
/// `licence` is inside `licences`, and a patch there would change letters out of
/// the middle of a word that no rule reported. The characters on each side are
/// read as the rule read them. Markup cuts a word into several runs, so the
/// runs beside this one count, and one that is not authored adds nothing. The
/// reading ends where the sentence does, and at an address where the rule read a
/// space in place of one.
///
/// The walk goes outward from the word and stops at the first character that
/// decides. To join the text of the block for each finding would take time in
/// proportion to its square (#1968).
fn is_part_of_a_word(
    runs: &[Run],
    index: usize,
    at: usize,
    word: &str,
    sentence: &Sentence,
    bound: WordBound,
) -> bool {
    let run = &runs[index];
    let start = run.span.start.offset + at;
    let end = start + word.len();
    let mut low = sentence.span.start.offset;
    let mut high = sentence.span.end.offset;
    if bound
        != (WordBound::Term {
            over_addresses: true,
        })
    {
        let addresses = &sentence.addresses;
        let before = addresses.partition_point(|address| address.end.offset <= start);
        if let Some(address) = addresses[..before].last() {
            low = low.max(address.end.offset);
        }
        let after = addresses.partition_point(|address| address.start.offset < end);
        if let Some(address) = addresses.get(after) {
            high = high.min(address.start.offset);
        }
    }
    let before = runs[..=index]
        .iter()
        .rev()
        .take_while(|run| run.span.end.offset > low)
        .flat_map(|run| within(run, low, start).chars().rev());
    let after = runs[index..]
        .iter()
        .take_while(|run| run.span.start.offset < high)
        .flat_map(|run| within(run, end, high).chars());
    bound.joins(word, before, after)
}

/// The authored text of `run` between two source offsets, one of which at
/// least is inside the run or at an end of it.
///
/// An entity, an escape and a hard break each read as fewer bytes than they
/// span, and each one is a run of its own, so such a run counts as a whole or not
/// at all. An address that ends on an entity gives an end inside of it, and the
/// entity is then a part of the address.
fn within(run: &Run, low: usize, high: usize) -> &str {
    let (from, to) = (run.span.start.offset, run.span.end.offset);
    if run.ownership != Ownership::Authored {
        return "";
    }
    if to - from != run.text.len() {
        return if low <= from && to <= high {
            &run.text
        } else {
            ""
        };
    }
    run.text
        .get(low.max(from) - from..high.min(to) - from)
        .unwrap_or("")
}

#[cfg(test)]
mod tests {
    use super::*;
    use headwater_doc::body::scan;

    fn sentence_patch(source: &str, word: &str, replacement: &str) -> Option<Patch> {
        bounded_patch(source, word, replacement, WordBound::Word)
    }

    fn bounded_patch(
        source: &str,
        word: &str,
        replacement: &str,
        bound: WordBound,
    ) -> Option<Patch> {
        let body = scan(source, source, 0);
        let sentences = body.sentences();
        sentences
            .iter()
            .find_map(|sentence| substitution("d.md", &body, sentence, word, replacement, bound))
    }

    #[test]
    fn a_word_in_authored_prose_gets_the_offset_it_occupies() {
        let source = "The behaviour of a check.\n";
        let Some(Patch::Text {
            start,
            end,
            expect,
            replacement,
            ..
        }) = sentence_patch(source, "behaviour", "behavior")
        else {
            panic!("no patch");
        };
        assert_eq!(&source[start..end], "behaviour");
        assert_eq!(expect, "behaviour");
        assert_eq!(replacement, "behavior");
    }

    /// The hazard this whole module exists for. A code span reaches a rule with
    /// its backticks removed, so an offset taken from the text a reader sees
    /// lands one character early inside the source.
    #[test]
    fn a_word_inside_a_code_span_gets_no_patch() {
        assert_eq!(
            sentence_patch("The `behaviour` flag.\n", "behaviour", "behavior"),
            None
        );
    }

    /// An address holds the word and the prose holds it too, on either side
    /// (#2861). The patch goes to the prose, and an address alone gets none.
    #[test]
    fn a_word_inside_an_address_is_passed_over_for_the_one_in_prose() {
        for (source, wanted) in [
            ("See https://e.org/behaviour for the behaviour.\n", Some(36)),
            ("See https://e.org/a-behaviour,behaviour.\n", None),
            (
                "See <https://e.org/behaviour> for the behaviour.\n",
                Some(38),
            ),
            ("See <https://e.org/behaviour>behaviour.\n", Some(29)),
            ("See (https://e.org/behaviour)behaviour.\n", Some(29)),
            (
                "See www.e.org/behaviour, x@behaviour.org, behaviour.\n",
                Some(42),
            ),
            ("The behaviour of https://e.org/behaviour.\n", Some(4)),
            ("See https://e.org/my_behaviour_page.\n", None),
            ("See https://e.org/behaviour.\n", None),
            ("See <https://e.org/behaviour>.\n", None),
        ] {
            let at = match sentence_patch(source, "behaviour", "behavior") {
                Some(Patch::Text { start, .. }) => Some(start),
                _ => None,
            };
            assert_eq!(at, wanted, "`{source}`");
        }
    }

    /// A word in a path gets no patch, and an address or a path gets one where
    /// the occurrence holds the whole of it (#2891).
    #[test]
    fn an_occurrence_that_cuts_a_path_is_passed_over_and_a_whole_one_is_not() {
        for (source, word, wanted) in [
            ("See docs/behaviour.md.\n", "behaviour", None),
            ("See docs/behaviour.md, behaviour.\n", "behaviour", Some(23)),
            ("See docs/old.md here.\n", "docs/old.md", Some(4)),
            ("See a/docs/old.md here.\n", "docs/old.md", None),
            ("See docs/old.md#a here.\n", "docs/old.md", None),
            (
                "See a/docs/old.md or docs/old.md.\n",
                "docs/old.md",
                Some(21),
            ),
            ("See docs/old.md a.md here.\n", "docs/old.md a.md", Some(4)),
            ("See docs/old.md a.mdx here.\n", "docs/old.md a", None),
        ] {
            let at = match sentence_patch(source, word, "new") {
                Some(Patch::Text { start, .. }) => Some(start),
                _ => None,
            };
            assert_eq!(at, wanted, "`{source}`");
        }
    }

    /// An address can start on the character after a word that ends in a letter
    /// no scheme holds. The word is prose, so it gets its patch.
    #[test]
    fn a_word_that_touches_the_start_of_an_address_is_prose() {
        let source = "The caf\u{e9}+https://e.org/x page.\n";
        let Some(Patch::Text { start, end, .. }) = sentence_patch(source, "caf\u{e9}", "bar")
        else {
            panic!("no patch");
        };
        assert_eq!(&source[start..end], "caf\u{e9}");
    }

    /// A quoted block is another author's words, and no rule reads one. The
    /// guard is here as well, because a patch is the irreversible half.
    #[test]
    fn a_word_inside_a_block_quote_gets_no_patch() {
        assert_eq!(
            sentence_patch("> The behaviour they describe.\n", "behaviour", "behavior"),
            None
        );
    }

    /// A link's text is authored prose, and the parser removed the brackets. So
    /// the offset has to come from the run rather than from the sentence, and
    /// this is the fixture that says it does.
    #[test]
    fn a_word_inside_a_links_text_gets_the_offset_of_the_text() {
        let source = "Read [the behaviour note](x.md) first.\n";
        let Some(Patch::Text { start, end, .. }) = sentence_patch(source, "behaviour", "behavior")
        else {
            panic!("no patch");
        };
        assert_eq!(&source[start..end], "behaviour");
        assert_eq!(start, source.find("behaviour").unwrap());
    }

    /// One paragraph is one run and several sentences, so the sentence is a
    /// window on the run. A patch that searched the whole run would report the
    /// second sentence's word against the first sentence's finding.
    #[test]
    fn a_sentence_is_a_window_on_the_run_that_holds_it() {
        let source = "First is fine. The behaviour follows.\n";
        let body = scan(source, source, 0);
        let sentences = body.sentences();
        assert_eq!(sentences.len(), 2);
        assert_eq!(
            substitution(
                "d.md",
                &body,
                &sentences[0],
                "behaviour",
                "behavior",
                WordBound::Word
            ),
            None
        );
        let Some(Patch::Text { start, .. }) = substitution(
            "d.md",
            &body,
            &sentences[1],
            "behaviour",
            "behavior",
            WordBound::Word,
        ) else {
            panic!("no patch for the sentence that writes it");
        };
        assert_eq!(start, source.find("behaviour").unwrap());
    }

    #[test]
    fn a_word_that_is_only_part_of_a_longer_word_gets_no_patch() {
        assert_eq!(
            sentence_patch("Two licences here.\n", "licence", "license"),
            None
        );
    }

    /// Each rule passes over some longer word that holds the letters of its own,
    /// and the patch passes over it too (#2899). `wanted` counts the occurrence
    /// that the patch goes to, from zero.
    #[test]
    fn the_bound_of_the_rule_says_which_occurrence_the_patch_goes_to() {
        let term = WordBound::Term {
            over_addresses: false,
        };
        let path = WordBound::Term {
            over_addresses: true,
        };
        let (token, spelling) = (WordBound::Token, WordBound::Word);
        let (first, second) = (Some(0), Some(1));
        for (source, word, bound, wanted) in [
            // One run.
            (
                "A widget-maker sells a widget here.",
                "widget",
                term,
                second,
            ),
            ("A sub-widget holds a widget here.", "widget", term, second),
            ("A widget-maker is here.", "widget", term, None),
            ("A widget_maker sells a widget here.", "widget", term, first),
            ("A widget\u{2013}maker sells it.", "widget", term, first),
            ("The behaviour-led one.", "behaviour", spelling, first),
            ("The well-behaviour one.", "behaviour", spelling, first),
            ("Do the don't-care bits, and don't.", "don't", token, second),
            ("Do the don't_care bits, and don't.", "don't", token, second),
            ("Do the don't/care bits, and don't.", "don't", token, second),
            (
                "Do the don't\u{2014}care, and don't.",
                "don't",
                token,
                second,
            ),
            ("Do well-don't bits, and don't.", "don't", token, second),
            ("Do the (don't), and don't.", "don't", token, first),
            ("Do the don't... bits.", "don't", token, first),
            // An apostrophe ends the word where it opens or closes a quotation
            // or a possessive (#2913).
            ("The widget's maker sells a widget.", "widget", term, first),
            ("The widget\u{2019}s maker is here.", "widget", term, first),
            ("The behaviour's cause.", "behaviour", spelling, first),
            (
                "The behaviour\u{2019}s cause.",
                "behaviour",
                spelling,
                first,
            ),
            ("The behaviour&#39;s cause.", "behaviour", spelling, first),
            ("The BEHAVIOUR'S cause.", "BEHAVIOUR", spelling, first),
            ("The behaviours' cause.", "behaviours", spelling, first),
            ("The 'behaviour' is here.", "behaviour", spelling, first),
            ("The widget's-end is here.", "widget", term, first),
            ("The widget's", "widget", term, first),
            ("The white it-widget's end.", "it-widget", term, first),
            // A path or a name of two parts has a possessive, although its last
            // part has none.
            ("The docs/how's end.", "docs/how", path, first),
            ("The docs/how\u{2019}s end.", "docs/how", path, first),
            ("The acme_now's end.", "acme_now", term, first),
            ("The acme_now\u{2019}s end.", "acme_now", term, first),
            ("The acme_now's end.", "now", term, first),
            ("The acme&#95;now's end.", "now", term, first),
            // The text of a link that is its label too.
            (
                "A [widget] of a widget.\n\n[widget]: x",
                "widget",
                term,
                second,
            ),
            (
                "A [widget][] of a widget.\n\n[widget]: x",
                "widget",
                term,
                second,
            ),
            (
                "A ![the widget] is it.\n\n[the widget]: x",
                "the widget",
                term,
                None,
            ),
            ("A [widget][b] of it.\n\n[b]: x", "widget", term, first),
            ("A [widget](x) of it.", "widget", term, first),
            ("A widget [b].\n\n[b]: x", "widget", term, first),
            ("A [b] widget.\n\n[b]: x", "widget", term, first),
            ("A [b.]widget.\n\n[b.]: x", "widget", term, first),
            (
                "A [b] [widget].\n\n[b]: x\n[widget]: x",
                "widget",
                term,
                None,
            ),
            ("[![widget]](y) is it.\n\n[widget]: x", "widget", term, None),
            // It is inside a longer word where a letter or a digit follows it.
            ("We can't, but we can.", "can", term, second),
            ("We can\u{2019}t go.", "can", term, None),
            ("We **can**'t go.", "can", term, None),
            ("We can&#39;t go.", "can", term, None),
            ("We can'2 go.", "can", term, None),
            ("The widget'so is here.", "widget", term, None),
            ("The widget's2 is here.", "widget", term, None),
            ("It was colour'd here.", "colour", spelling, None),
            ("See L'behaviour here.", "behaviour", spelling, None),
            ("See L\u{2019}**widget** here.", "widget", term, None),
            // A contraction that ends as a possessive does.
            ("Let's go.", "Let", term, None),
            ("Let's go.", "Let", spelling, None),
            ("Where's it.", "Where", term, None),
            ("How\u{2019}s it.", "How", spelling, None),
            ("See 2'widget here.", "widget", term, None),
            ("And that\u{2019}s it.", "And that", term, None),
            ("They say so's it.", "say so", term, None),
            ("They say so\u{2019}s it.", "say so", term, None),
            ("When/how's it.", "how", term, None),
            ("He says 'don't' and we don't.", "don't", token, second),
            // Markup between the word and the rest of the longer one.
            ("A **widget**-maker sells a widget.", "widget", term, second),
            ("A sub-**widget** sells a widget.", "widget", term, second),
            ("A **widget**s sells a widget.", "widget", term, second),
            (
                "A **widget**'s maker sells a widget.",
                "widget",
                term,
                first,
            ),
            ("A widget&#45;maker sells a widget.", "widget", term, second),
            ("A &#45;widget sells a widget.", "widget", term, second),
            ("A **widget** sells it.", "widget", term, first),
            ("Do the **don't**-care, and don't.", "don't", token, second),
            ("Do care-**don't** bits, and don't.", "don't", token, second),
            ("Do the **don't**&nbsp;care bits.", "don't", token, first),
            (
                "Do the don't\\_care bits, and don't.",
                "don't",
                token,
                second,
            ),
            (
                "**behaviour**ally sound behaviour.",
                "behaviour",
                spelling,
                second,
            ),
            ("**behaviour**-led.", "behaviour", spelling, first),
            // A line break is white space.
            ("A widget\n-maker sells a widget.", "widget", term, first),
            ("Do the don't\ncare bits.", "don't", token, first),
            ("Do the don't  \ncare bits.", "don't", token, first),
            // A run that is not authored adds nothing, so the text on its two
            // sides reads as one word.
            ("A widget`x`-maker sells a widget.", "widget", term, second),
            ("A widget`x` sells a widget.", "widget", term, first),
            (
                "A <b>widget</b>-maker sells a widget.",
                "widget",
                term,
                second,
            ),
            ("Do the don't`x`care, and don't.", "don't", token, second),
            (
                "A widget\"x\"-maker sells a widget.",
                "widget",
                term,
                second,
            ),
            // The sentence ends before the quotation mark that closes it.
            ("He said 'we don't.' Then he left.", "don't", token, first),
            // An address reads as a space, or as its own text where the rule
            // read it.
            (
                "A <https://e.org/x>widget sells a widget.",
                "widget",
                term,
                first,
            ),
            (
                "A widget<https://e.org/x> sells a widget.",
                "widget",
                term,
                first,
            ),
            (
                "A <https://e.org/x>don't, and don't.",
                "don't",
                token,
                first,
            ),
            (
                "A don't<https://e.org/x>, and don't.",
                "don't",
                token,
                first,
            ),
            ("A <https://e.org/x>a/b or a/b.", "a/b", path, second),
            ("A a/b<https://e.org/x> or a/b.", "a/b", path, second),
            // The address that counts is the nearest one on each side.
            (
                "At <https://e.org/x> a <https://e.org/y>widget or widget.",
                "widget",
                term,
                first,
            ),
            (
                "At widget<https://e.org/x> or <https://e.org/y> or widget.",
                "widget",
                term,
                first,
            ),
            (
                "At <https://e.org/x> a widget-maker or widget.",
                "widget",
                term,
                second,
            ),
            (
                "A caf\u{e9}https://e.org/x or caf\u{e9}.",
                "caf\u{e9}",
                term,
                first,
            ),
            // An entity that touches the edge of what the rule read is outside.
            (
                "At https://e.org/a&#98;\u{2014}don't, and don't.",
                "don't",
                token,
                first,
            ),
            (
                "He said 'we don't.&#39; Then he left.",
                "don't",
                token,
                first,
            ),
        ] {
            let source = format!("{source}\n");
            let at = match bounded_patch(&source, word, "new", bound) {
                Some(Patch::Text { start, .. }) => {
                    Some(source.match_indices(word).position(|(at, _)| at == start))
                }
                _ => None,
            };
            assert_eq!(at, wanted.map(Some), "`{source}`");
        }
    }

    /// A source that escapes an entity spends more bytes than its text reads,
    /// and the offsets still land. The parser gives the entity a run of its
    /// own, so the run that holds the word is its own source bytes. A change
    /// that merged the two runs would move this patch, which is what the
    /// fixture is here to catch.
    #[test]
    fn an_entity_beside_a_word_does_not_move_the_words_offset() {
        let source = "Ampersand &amp; behaviour together.\n";
        let Some(Patch::Text { start, end, .. }) = sentence_patch(source, "behaviour", "behavior")
        else {
            panic!("no patch");
        };
        assert_eq!(&source[start..end], "behaviour");
    }

    /// The guard itself, over a run built by hand. Nothing in this corpus
    /// produces one, and a patch is the irreversible half, so the refusal is
    /// tested rather than assumed.
    #[test]
    fn a_run_that_reads_fewer_bytes_than_it_spans_gets_no_patch() {
        use headwater_doc::body::{Block, BlockKind, Run};
        use headwater_doc::{Position, Span};
        let run = Run {
            text: "the behaviour of it".to_string(),
            // Two bytes wider than the text, which is what an escape does.
            span: Span::new(Position::new(1, 1, 0), Position::new(1, 22, 21)),
            ownership: Ownership::Authored,
            struck: false,
        };
        let block = Block {
            kind: BlockKind::Paragraph,
            span: run.span,
            quote_depth: 0,
            runs: vec![run],
            soft_breaks: Vec::new(),
            info: None,
            footnote: false,
        };
        let body = Body {
            blocks: vec![block],
            links: Vec::new(),
        };
        let sentence = &body.sentences()[0];
        assert_eq!(
            substitution(
                "d.md",
                &body,
                sentence,
                "behaviour",
                "behavior",
                WordBound::Word
            ),
            None
        );
    }
}
