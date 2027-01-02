// SPDX-License-Identifier: Apache-2.0
//! Turning a [`Plan`] into bytes, and putting the bytes on a tree.
//!
//! Two documents can move. The new one, which this crate composes whole, and
//! the document at the far end of each edge whose reciprocity is required.
//!
//! # The far end is spliced, and the result is read back before it lands
//!
//! [Q4](../../../../docs/decisions/0004-relation-storage.md) makes front matter
//! the one place an edge is authored, and reciprocity obliges the far document
//! to declare its half. Nobody maintains that half by hand at any scale, which
//! is the finding the decision-record doctrine reports about `adr-tools` and
//! `log4brains`, and it is most of what a scaffolder is for.
//!
//! A splice makes one assumption that no declaration states: that a nested
//! block is indented by two spaces, which is what every document of this corpus
//! writes. The assumption is safe because it is tested rather than trusted.
//! [`splice`] parses its own result and looks for the half it wrote. A file
//! whose shape the splice guessed wrong fails that read, and the run refuses
//! with [`crate::Refusal::ReciprocalUnwritable`] having written nothing.
//!
//! # Nothing is written until everything can be, and this is where that became
//! true of the writing rather than of the composing
//!
//! [`compose`] composes every byte of every file before any of it reaches disk.
//! That was the whole of the claim for a long time, and it was a claim about
//! the phase that cannot fail: underneath it, [`apply`] was a loop of
//! `std::fs::write` that stopped on the first error with every file before it
//! written. The run it left behind was the exact state the reciprocity rule
//! exists to report — a new document declaring one half of an edge, with the
//! other half nowhere — and the corpus then failed its own commit gate over a
//! document the author never chose to keep.
//!
//! [`apply`] now goes through [`crate::tree::Reserved`], in the order that
//! decides everything:
//!
//! 1. [`crate::tree::Reserved::over`] opens every document this run will
//!    **edit**. No byte moves, so the failure that actually happens — a
//!    reciprocal end that is read-only — refuses here with the tree exactly as
//!    it was and nothing to undo.
//! 2. [`crate::tree::Reserved::making`] creates the one document this run
//!    **makes**, through `create_new`, so *this run made it* is an answer the
//!    kernel returned.
//! 3. [`crate::tree::Reserved::commit`] writes, reads every path back, and on a
//!    failure puts every edited file back and unlinks the created one.
//!
//! **A crash between two writes is still uncovered**, as
//! [`crate::tree`]'s own comment says and as no user-space scheme covers
//! without a journal. What is covered is the failure a run is still there to
//! undo.

use crate::{Half, Plan, Refusal};
use std::path::Path;

/// The new document, whole.
pub fn render(plan: &Plan) -> String {
    let mut out = String::from("---\n");
    if let Some(minting) = &plan.minting {
        out.push_str(&format!("id: {}\n", minting.id));
    }
    for field in &plan.fields {
        match field.quoted {
            true => out.push_str(&format!("{}: {}\n", field.key, quoted(&field.value))),
            false => out.push_str(&format!("{}: {}\n", field.key, field.value)),
        }
    }
    // Nobody has accepted a document this run writes, so it is `asserted`, and
    // an edge onto it is decided rather than skipped (#1409). `accepted_by` is
    // forbidden at `asserted` by authoring and lifecycle
    // (docs/spec/authoring-and-lifecycle.md). `drafted_by` is recommended
    // there, and it is written when the caller resolved one: the CLI from
    // `--drafted-by` or the root's git identity, the protocol surface never
    // (#2153). No `activity` and no `agency`, because the engine knows
    // neither. The block is not a `Field`, so `Plan::assisted` does not count
    // it.
    out.push_str("provenance:\n  warrant: asserted\n");
    if let Some(drafted_by) = &plan.drafted_by {
        out.push_str(&format!("  drafted_by: {}\n", scalar(drafted_by)));
    }
    if !plan.edges.is_empty() {
        // One key per relation, in the order the caller first named it. Two
        // `--relates` of one relation are two items under one key, because a
        // second key of one name is a mapping the parser refuses (#1560).
        out.push_str("relations:\n");
        let mut named: Vec<&str> = Vec::new();
        for edge in &plan.edges {
            if !named.contains(&edge.relation.as_str()) {
                named.push(&edge.relation);
            }
        }
        for relation in named {
            out.push_str(&format!("  {relation}:\n"));
            for edge in plan.edges.iter().filter(|edge| edge.relation == relation) {
                out.push_str(&format!("    - {}\n", scalar(&edge.target)));
            }
        }
    }
    out.push_str("---\n\n");
    out.push_str(&format!("# {}\n", plan.title));
    for section in &plan.sections {
        // The prompt is the check crate's, so that the rule which names an
        // unwritten section reads the same string this line writes.
        out.push_str(&format!(
            "\n## {}\n\n{}\n",
            section.heading,
            headwater_check::placeholder::SECTION_PROMPT
        ));
    }
    out
}

/// A relation target as a YAML scalar: plain where a plain scalar reads back as
/// the same string, and quoted where it does not.
///
/// An identifier is always plain. A path is not: `@scope/index.js` opens with
/// `@`, which YAML reserves, so a plain write of it is a document the next
/// command refuses (#1560).
///
/// A file named `123`, `true` or `~` is quoted too. This engine reads every
/// scalar as text, so a plain write binds; but the YAML 1.2 core schema types
/// those three as an integer, a boolean and a null, and so does every other
/// reader of the front matter. The test is the core schema's own predicates,
/// asked of the target as a plain scalar (#1629).
///
/// A YAML 1.1 reader, PyYAML among them, also types `yes`, `no`, `on`, `off`,
/// `y` and `n` as booleans, so those are quoted too ([`YAML_1_1_BOOLEANS`]).
pub(crate) fn scalar(target: &str) -> String {
    let as_plain = headwater_yaml::Scalar {
        text: target.to_string(),
        style: headwater_yaml::Style::Plain,
    };
    let typed = {
        use headwater_yaml::core_schema::{as_bool, as_float, as_int, as_null};
        as_null(&as_plain)
            || as_bool(&as_plain).is_some()
            || as_int(&as_plain).is_some()
            || as_float(&as_plain).is_some()
            || YAML_1_1_BOOLEANS.contains(&target)
    };
    match !typed && reads_back_plain(target) {
        true => target.to_string(),
        false => quoted(target),
    }
}

/// Whether `text`, written as a plain scalar, parses and reads back as the
/// same text: not empty, no indicator at its start, no `: ` or ` #` inside,
/// no space or colon at its end, and no line break or tab.
fn reads_back_plain(text: &str) -> bool {
    !text.is_empty()
        && !text.starts_with(|c: char| "*&!|>%@`'\"#[]{},?:- ".contains(c))
        && !text.ends_with([' ', ':'])
        && !text.contains(": ")
        && !text.contains(" #")
        && !text.contains(['\n', '\r', '\t'])
}

/// An attribute value, or the one target of a half, as a YAML scalar: plain
/// where it reads back as the same text, and quoted where a plain write would
/// not parse or would read back as other text.
///
/// A scope is free prose, so `Only part 3: the audit` is an ordinary value,
/// and a plain write of it is a front-matter block the next command refuses
/// (#1721). A value the core schema types, such as `8`, stays plain, unlike a
/// target in [`scalar`]: an attribute may declare an integer type, and this
/// engine reads the plain value back as the same text.
fn attribute_value(value: &str) -> String {
    match reads_back_plain(value) {
        true => value.to_string(),
        false => quoted(value),
    }
}

/// The plain scalars a YAML 1.1 reader types as a boolean and the 1.2 core
/// schema reads as a string, in each case form that YAML 1.1 lists.
const YAML_1_1_BOOLEANS: &[&str] = &[
    "y", "Y", "yes", "Yes", "YES", "n", "N", "no", "No", "NO", "on", "On", "ON", "off", "Off",
    "OFF",
];

/// A scalar as a double-quoted YAML string.
///
/// Everything that is not a date, an integer or a value from a closed set goes
/// through it. A title with a colon in it is the ordinary case, and a payload
/// that does not load is a payload the next command refuses against the wrong
/// file.
pub(crate) fn quoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

/// One file this run will write, composed and not yet on disk.
pub struct Composed {
    pub path: String,
    pub text: String,
    /// Whether the file is new, which is what a report says and what an
    /// overwrite guard reads.
    pub created: bool,
}

/// Compose every file, and write none.
///
/// The caller writes them, so a dry run and a real one differ by one loop
/// rather than by a second composer.
///
/// # Exactly one entry is new, and it is the first
///
/// The vector opens with the document this run makes, and every entry appended
/// after it is a reciprocal end this function `read_to_string`'d off the tree.
/// A reciprocal can never be the new document either: [`crate::propose`] refuses
/// with [`Refusal::TargetUnresolved`] unless the far end already carries the
/// identifier the edge names, and with [`Refusal::PathTaken`] unless the new
/// path is free. So the invariant [`apply`] reads is established here, and
/// [`apply`] refuses rather than picking when it does not hold.
pub fn compose(root: &Path, plan: &Plan) -> Result<Vec<Composed>, Refusal> {
    let mut composed = vec![Composed {
        path: plan.path.clone(),
        text: render(plan),
        created: true,
    }];

    for edge in &plan.edges {
        let Some(half) = &edge.reciprocal else {
            continue;
        };
        let existing = std::fs::read_to_string(root.join(&half.path)).map_err(|error| {
            Refusal::ReciprocalUnwritable {
                path: half.path.clone(),
                why: error.to_string(),
            }
        })?;
        // A second edge into the same document reads the text this run already
        // composed, so two halves into one file both land.
        let source = composed
            .iter()
            .find(|file| file.path == half.path)
            .map(|file| file.text.clone())
            .unwrap_or(existing);
        let spliced = splice(&source, half)?;
        match composed.iter_mut().find(|file| file.path == half.path) {
            Some(file) => file.text = spliced,
            None => composed.push(Composed {
                path: half.path.clone(),
                text: spliced,
                created: false,
            }),
        }
    }
    Ok(composed)
}

/// Write what [`compose`] produced: all of it, or none of it.
///
/// The documents this run edits are reserved first and the document it makes is
/// created after them, which is the ordering [`crate::tree`] argues for at
/// length. A failure at the reservation leaves the tree untouched, and a failure
/// after it puts every edited file back and unlinks the created one.
///
/// # `created` routes, and never licenses
///
/// The flag says which entry [`compose`] planned to make, and routing on it is
/// safe because a wrong answer is caught rather than acted on: an entry marked
/// new whose path is taken fails `create_new` with `AlreadyExists` and refuses,
/// and an entry marked old that is not there fails the reservation's open. What
/// the flag never does is license the unlink. The undo removes the path
/// `create_new` returned `Ok` for, so the licence is a syscall's answer and not
/// a bool three functions upstream.
pub fn apply(root: &Path, composed: &[Composed]) -> Result<(), Refusal> {
    let new: Vec<&Composed> = composed.iter().filter(|file| file.created).collect();
    let [new] = new[..] else {
        return Err(Refusal::NotOneDocument { created: new.len() });
    };
    let editing = composed
        .iter()
        .filter(|file| !file.created)
        .map(|file| crate::tree::Composed {
            path: file.path.clone(),
            text: file.text.clone(),
        })
        .collect();

    crate::tree::Reserved::over(root, editing)
        .map_err(|unopened| Refusal::TargetUnopened {
            path: unopened.path,
            why: unopened.why,
        })?
        .making(root, &new.path, new.text.clone())
        .map_err(|unopened| Refusal::DocumentUncreated {
            path: unopened.path,
            why: unopened.why,
        })?
        .commit()
        .map_err(|halted| halted_refusal(&halted))?;
    Ok(())
}

/// The refusal a halted write reports: the file that stopped it, the
/// rollback's own account, and the created document still on the tree, which
/// a claim made for it must stand behind (#2041).
pub(crate) fn halted_refusal(halted: &crate::tree::Halted) -> Refusal {
    Refusal::WriteHalted {
        path: halted.path().to_string(),
        report: halted.to_string(),
        left: halted.left().map(str::to_string),
    }
}

/// Put one edge half into a document's front matter, and read the result back.
///
/// # Replace when the target is already there, append otherwise
///
/// A relation's item list holds at most one entry per target — [the taxonomy model](../../../../docs/spec/taxonomy-model.md) states
/// that no attribute name collides with `to`, and the importer's own
/// `RepeatedLink` refusal holds it at plan time, so two entries for one
/// target is not a shape this system produces on purpose. When `half.relation`
/// already carries an entry whose identity (the mapping form's `to`, or the
/// bare form's own value) matches the half's, member for member where the
/// target is a list (#2016), this function replaces that
/// entry's lines in place rather than appending a second one beside it. Every
/// attribute value, `half`'s own included, is ignored for the match — that is
/// exactly the field an update is for, most visibly `verified_revision` when
/// a re-import runs after the snapshot's revision moved. Only when no entry
/// matches does the function fall back to the append it always did.
pub fn splice(source: &str, half: &Half) -> Result<String, Refusal> {
    let refuse = |why: &str| Refusal::ReciprocalUnwritable {
        path: half.path.clone(),
        why: why.to_string(),
    };

    let mut lines: Vec<String> = source.lines().map(str::to_string).collect();
    if lines.first().map(String::as_str) != Some("---") {
        return Err(refuse("the file opens with no front-matter block"));
    }
    let close = lines
        .iter()
        .enumerate()
        .skip(1)
        .find(|(_, line)| line.as_str() == "---")
        .map(|(position, _)| position)
        .ok_or_else(|| refuse("the front-matter block is never closed"))?;

    // An entry with no attribute is a bare target reference, and one with
    // attributes is the mapping form that the taxonomy model (docs/spec/taxonomy-model.md) declares: `to`, and the
    // declared attributes beside it. The two forms are one list, so a relation
    // that already holds one takes the other.
    // A list target is written as a flow list of its members, in the order
    // the half holds them, which is the author's (#2016).
    let target = match &half.members {
        Some(members) => format!(
            "[{}]",
            members
                .iter()
                .map(|member| flow(member))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        // A pattern such as `**/*.py` or `{consumer}/**` opens with a YAML
        // indicator, so a plain write of it does not parse (#2988).
        None => attribute_value(&half.id),
    };
    let entry: Vec<String> = match half.attributes.is_empty() {
        true => vec![format!("    - {target}")],
        false => {
            let mut lines = vec![format!("    - to: {target}")];
            for (name, value) in &half.attributes {
                lines.push(format!("      {name}: {}", attribute_value(value)));
            }
            lines
        }
    };
    match block_of("relations:", &lines, 1, close) {
        None => {
            let mut block = vec!["relations:".to_string(), format!("  {}:", half.relation)];
            block.extend(entry);
            lines.splice(close..close, block);
        }
        Some((start, end)) => {
            let key = format!("  {}:", half.relation);
            match block_of(&key, &lines, start + 1, end) {
                None => {
                    let mut block = vec![key];
                    block.extend(entry);
                    lines.splice(end..end, block);
                }
                Some((_, items_end)) => match existing_entry(source, half) {
                    Some((start, end)) => {
                        lines.splice(start..end, entry);
                    }
                    None => {
                        lines.splice(items_end..items_end, entry);
                    }
                },
            }
        }
    }

    let mut spliced = lines.join("\n");
    if source.ends_with('\n') {
        spliced.push('\n');
    }

    // The read back. The splice guessed an indentation, and this is where the
    // guess is tested rather than trusted.
    let parsed = headwater_doc::parse(&spliced)
        .map_err(|errors| refuse(&format!("{} parse errors", errors.len())))?;
    let written = parsed
        .facets
        .get("relations")
        .and_then(|block| block.value.as_map())
        .and_then(|block| block.get(&half.relation))
        .and_then(|targets| targets.value.as_seq())
        .map(|targets| targets.iter().any(|target| holds(&target.value, half)))
        .unwrap_or(false);
    match written {
        true => Ok(spliced),
        false => Err(refuse(
            "the spliced block does not read back as the edge half it wrote",
        )),
    }
}

/// Whether one entry of a relation's target list is the half that was written.
///
/// Both forms, and every attribute. An entry that reads back with the right
/// target and a lost attribute is a different edge from the one composed, and
/// the caller of the splice is the one that recorded what the attribute is for.
///
/// The target is compared member for member, so a list that reads back with
/// a member split at a comma, or with its members in another order, is not
/// the half that was written (#2016).
fn holds(value: &headwater_yaml::Value, half: &Half) -> bool {
    if identity(value) != Some(half.identity()) {
        return false;
    }
    let Some(map) = value.as_map() else {
        return half.attributes.is_empty();
    };
    let text = |key: &str| {
        map.get(key)
            .and_then(|node| node.value.as_scalar())
            .map(|scalar| scalar.text.as_str())
    };
    !half.attributes.is_empty()
        && half
            .attributes
            .iter()
            .all(|(name, expected)| text(name) == Some(expected.as_str()))
}

/// A member of a flow list as YAML text that reads back as `member`:
/// [`scalar`]'s choice, and quoted wherever a flow indicator inside it would
/// end the member or open another node, which a plain scalar outside a flow
/// list may hold. The read-back in [`splice`] holds the choice, so a member
/// this misjudges is a refusal and not a wrong entry (#2016).
fn flow(member: &str) -> String {
    match member.contains([',', '[', ']', '{', '}']) {
        true => quoted(member),
        false => scalar(member),
    }
}

/// The 0-indexed, half-open line range of the entry already in `half.relation`'s
/// list that targets `half.id`, read from `source` as it stood before this
/// splice's own surgery.
///
/// `None` covers three cases the caller treats alike: the relation holds no
/// such entry, the document declares no such relation at all, and `source`
/// fails to reparse — which should not happen, since it is always
/// previously-valid text, but a caller that meets it anyway falls through to
/// the append this function performed unconditionally before this match
/// existed.
///
/// # The span arithmetic, and why it differs by form
///
/// A bare-form entry's span is inclusive at the line level: `start.line ==
/// end.line` for a one-line item. A mapping-form entry's span is exclusive
/// past the end: `end.line` is the file line *after* the item's last content
/// line, which is what lets a multi-line item's range compose with the next
/// one without overlap. Both were measured against the real parser rather
/// than assumed. Converting 1-indexed span lines to the 0-indexed half-open
/// range [`Vec::splice`] wants, and unifying the two forms, takes one line of
/// arithmetic: the end is `end.line - 1`, floored at one past the start so a
/// bare entry's inclusive single line still yields a range that covers it.
fn existing_entry(source: &str, half: &Half) -> Option<(usize, usize)> {
    let parsed = headwater_doc::parse(source).ok()?;
    let items = parsed
        .facets
        .get("relations")?
        .value
        .as_map()?
        .get(&half.relation)?
        .value
        .as_seq()?;
    let wanted = half.identity();
    let item = items
        .iter()
        .find(|item| identity(&item.value).as_ref() == Some(&wanted))?;
    let start = item.span.start.line - 1;
    let end = (item.span.end.line - 1).max(start + 1);
    Some((start, end))
}

/// The target identity an entry names: the mapping form's `to`, or the bare
/// form's own scalar. Every attribute value is ignored on purpose — [the taxonomy model](../../../../docs/spec/taxonomy-model.md)'s
/// "no attribute name collides with `to`" makes this injective over what
/// legitimately varies between two proposals for the same target, and
/// `verified_revision` is exactly the attribute a re-import at a moved
/// revision means to overwrite rather than match on.
///
/// The identity is a sequence of members, so a list target, bare `- [a, b]`
/// or `- to: [a, b]`, is matched member for member and in order, and a scalar
/// is a list of one (#2016). The joined text the check names a list by is
/// never compared, because a member may hold a comma itself. `None` where a
/// member is not a scalar, which the graph refuses as a target too.
fn identity(value: &headwater_yaml::Value) -> Option<Vec<&str>> {
    let target = match value.as_map() {
        Some(map) => &map.get("to")?.value,
        None => value,
    };
    match target.as_seq() {
        Some(members) => members
            .iter()
            .map(|member| member.value.as_scalar().map(|scalar| scalar.text.as_str()))
            .collect(),
        None => target.as_scalar().map(|scalar| vec![scalar.text.as_str()]),
    }
}

/// The extent of a block that opens with `header`, between two line numbers.
///
/// The block runs from its header to the first later line indented no further
/// than the header is. `(header line, one past the last line of the block)`.
fn block_of(header: &str, lines: &[String], from: usize, to: usize) -> Option<(usize, usize)> {
    let depth = header.len() - header.trim_start().len();
    let start = (from..to).find(|position| lines[*position] == header)?;
    let mut end = start + 1;
    while end < to {
        let line = &lines[end];
        let indent = line.len() - line.trim_start().len();
        if !line.trim().is_empty() && indent <= depth {
            break;
        }
        end += 1;
    }
    Some((start, end))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn half(id: &str, attributes: &[(&str, &str)]) -> Half {
        Half {
            relation: "audited_by".to_string(),
            path: "corpus/spec/02-the-second-part.md".to_string(),
            id: id.to_string(),
            members: None,
            attributes: attributes
                .iter()
                .map(|(name, value)| (name.to_string(), value.to_string()))
                .collect(),
        }
    }

    /// The read-back compares a list target member for member and in order,
    /// so an entry whose list reads back reordered, split at a comma, or
    /// joined into one scalar is not the half that was written (#2016).
    #[test]
    fn the_read_back_compares_a_list_target_member_for_member() {
        let listed = Half {
            members: Some(vec!["a.sh".to_string(), "x, y.sh".to_string()]),
            ..half("a.sh, x, y.sh", &[("verified_revision", "sha256:ab")])
        };
        let read = |target: &str| {
            let source = format!(
                "---\nid: D-1\nrelations:\n  audited_by:\n    - to: {target}\n      \
                 verified_revision: sha256:ab\n---\n\n# D\n"
            );
            let parsed = headwater_doc::parse(&source).expect("the entry parses");
            let entries = parsed
                .facets
                .get("relations")
                .and_then(|block| block.value.as_map())
                .and_then(|block| block.get("audited_by"))
                .and_then(|targets| targets.value.as_seq())
                .expect("a list")
                .to_vec();
            holds(&entries[0].value, &listed)
        };
        assert!(read("[a.sh, \"x, y.sh\"]"));
        for wrong in [
            "[\"x, y.sh\", a.sh]",
            "[a.sh, x, y.sh]",
            "\"a.sh, x, y.sh\"",
            "[a.sh]",
        ] {
            assert!(!read(wrong), "`{wrong}` is not the half");
        }
    }

    /// A target that opens with a YAML indicator is quoted, and an entry that
    /// already names it is replaced. A target that reads back plain, a number
    /// included, keeps its bytes.
    #[test]
    fn a_target_is_written_so_that_it_reads_back_as_the_same_text() {
        let source = "---\nid: DR-FIX-0011\n---\n\n# A document\n";
        for (target, written) in [
            ("{consumer}/**/*.java", "\"{consumer}/**/*.java\""),
            ("**/*.py", "\"**/*.py\""),
            ("src/api/**", "src/api/**"),
            ("12345", "12345"),
        ] {
            let bare = splice(source, &half(target, &[])).expect("it splices");
            assert!(bare.contains(&format!("    - {written}\n")), "{bare}");
            let stamped = splice(&bare, &half(target, &[("verified_revision", "sha256:ab")]))
                .expect("it splices again");
            let entry = format!("  audited_by:\n    - to: {written}\n      verified_revision");
            assert!(stamped.contains(&entry), "{stamped}");
            assert_eq!(stamped.matches(target).count(), 1, "{stamped}");
        }
    }

    /// An attribute value that a plain write would not read back is quoted,
    /// and the spliced block parses with the value the half carries: a scope
    /// is free prose, and a colon or ` #` in it is ordinary (#1721). A typed
    /// value such as `8` stays plain.
    #[test]
    fn an_attribute_value_is_written_so_that_it_reads_back_as_the_same_text() {
        let source = "---\nid: DR-FIX-0011\n---\n\n# A document\n";
        for value in [
            "Only part 3: the audit",
            "x # y",
            "a: b",
            "[draft] scope",
            "*star",
            "- a list?",
            "@scope",
            " leading space",
            "trailing colon:",
            "two\nlines",
            "a \"quoted\" word and a \\ slash",
            "the storage choice",
            "8",
        ] {
            let spliced = splice(source, &half("12345", &[("scope", value)]))
                .unwrap_or_else(|refusal| panic!("`{value}` splices: {refusal:?}"));
            let parsed = headwater_doc::parse(&spliced)
                .unwrap_or_else(|error| panic!("`{value}` parses:\n{spliced}\n{error:?}"));
            let entry = parsed
                .facets
                .get("relations")
                .and_then(|block| block.value.as_map())
                .and_then(|block| block.get("audited_by"))
                .and_then(|targets| targets.value.as_seq())
                .and_then(|entries| entries.first())
                .and_then(|entry| entry.value.as_map())
                .expect("one mapping entry");
            let read = entry
                .get("scope")
                .and_then(|scope| scope.value.as_scalar())
                .map(|scalar| scalar.text.clone());
            assert_eq!(
                read.as_deref(),
                Some(value),
                "`{value}` reads back\n{spliced}"
            );
        }
        assert_eq!(attribute_value("8"), "8", "a typed value stays plain");
        assert_eq!(
            attribute_value("the storage choice"),
            "the storage choice",
            "plain prose stays plain"
        );
    }

    /// A target the YAML 1.2 core schema would type is quoted, and every other
    /// plain-safe target stays plain (#1629).
    #[test]
    fn a_target_the_core_schema_would_type_is_quoted() {
        for typed in [
            "123", "true", "~", "null", "False", "0x1f", "-7", "1.5", ".inf", "", "yes", "No",
            "ON", "off", "y", "N",
        ] {
            assert_eq!(scalar(typed), quoted(typed), "`{typed}` is quoted");
        }
        for text in ["src/widget.rs", "DR-FIX-0007", "1.2.3", "truth", "123a"] {
            assert_eq!(scalar(text), text, "`{text}` stays plain");
        }
    }

    /// A target already present is replaced, not duplicated — growing from
    /// the bare form to the mapping form because the new half carries an
    /// attribute the old entry did not.
    #[test]
    fn a_present_target_is_replaced_not_duplicated_when_it_grows() {
        let source = "\
---
id: DR-FIX-0009
relations:
  audited_by:
    - 12345
---

# A document
";
        let spliced = splice(source, &half("12345", &[("verified_revision", "8")]))
            .expect("a present bare target replaces");
        assert_eq!(
            spliced.matches("12345").count(),
            1,
            "one entry, not two:\n{spliced}"
        );
        assert!(spliced.contains("    - to: 12345\n      verified_revision: 8"));
        assert!(!spliced.contains("    - 12345\n"));
    }

    /// The same direction, shrinking: a mapping-form entry with two
    /// attributes is replaced by one with a single attribute, and the line
    /// the old entry no longer needs does not survive the splice.
    #[test]
    fn a_present_target_is_replaced_not_duplicated_when_it_shrinks() {
        let source = "\
---
id: DR-FIX-0010
relations:
  audited_by:
    - to: 12345
      verified_revision: 7
      note: something
---

# A document
";
        let spliced = splice(source, &half("12345", &[("verified_revision", "8")]))
            .expect("a present mapping target replaces");
        assert_eq!(
            spliced.matches("12345").count(),
            1,
            "one entry, not two:\n{spliced}"
        );
        assert!(spliced.contains("    - to: 12345\n      verified_revision: 8"));
        assert!(!spliced.contains("verified_revision: 7"));
        assert!(!spliced.contains("note: something"));
    }

    /// The decisive shape for #384: same attribute name, a revision that
    /// moved. The line count does not change, and the value still updates in
    /// place rather than appending a second entry.
    #[test]
    fn a_present_target_is_replaced_when_only_an_attribute_value_moves() {
        let source = "\
---
id: DR-FIX-0011
relations:
  audited_by:
    - to: 12345
      verified_revision: 7
---

# A document
";
        let spliced = splice(source, &half("12345", &[("verified_revision", "8")]))
            .expect("a present mapping target replaces");
        assert_eq!(
            spliced.matches("12345").count(),
            1,
            "one entry, not two:\n{spliced}"
        );
        assert!(spliced.contains("    - to: 12345\n      verified_revision: 8"));
        assert!(!spliced.contains("verified_revision: 7"));
    }

    /// A target not already present is still appended, on a relation the
    /// document declares with no items under it yet.
    #[test]
    fn an_absent_target_is_appended_on_an_empty_relation() {
        let source = "\
---
id: DR-FIX-0012
relations:
  audited_by:
---

# A document
";
        let spliced =
            splice(source, &half("12345", &[])).expect("an empty relation still takes an entry");
        assert!(spliced.contains("  audited_by:\n    - 12345"));
    }

    /// A target not already present is still appended when the document has
    /// no `audited_by` relation at all, only other relations populated.
    #[test]
    fn an_absent_target_is_appended_on_a_document_with_other_relations() {
        let source = "\
---
id: DR-FIX-0013
relations:
  superseded_by:
    - DR-FIX-0001
---

# A document
";
        let spliced = splice(source, &half("12345", &[]))
            .expect("a document with other relations still takes a new one");
        assert!(spliced.contains("  audited_by:\n    - 12345"));
        assert!(spliced.contains("  superseded_by:\n    - DR-FIX-0001"));
    }

    /// A target not already present is still appended alongside other
    /// targets already declared under the same relation.
    #[test]
    fn an_absent_target_is_appended_beside_other_targets_of_the_same_relation() {
        let source = "\
---
id: DR-FIX-0014
relations:
  audited_by:
    - 99999
---

# A document
";
        let spliced = splice(source, &half("12345", &[("verified_revision", "8")]))
            .expect("a new target appends beside an existing one");
        assert!(spliced.contains("    - 99999"));
        assert!(spliced.contains("    - to: 12345\n      verified_revision: 8"));
    }
}
