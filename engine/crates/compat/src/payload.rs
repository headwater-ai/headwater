// SPDX-License-Identifier: Apache-2.0
//! A migration payload, accounted against what this corpus measured.
//!
//! [Distribution and federation](../../../../docs/spec/distribution-and-federation.md#upgrading)
//! asks the upgrade report for "which migration steps apply, split into
//! mechanical and judgment-bearing". This module is that half of the report, and
//! it is the half that turns a step's claim into a measurement.
//!
//! # What makes a step's remedy true rather than asserted
//!
//! A step declares nothing about which dimension it remedies. The subject fixes
//! it ([`headwater_resolve::migration::Subject::remedies`]), and what this
//! module adds is the other end: the documents of *this* corpus that the step
//! names, read off the census, beside the documents that the measurement
//! reports as no longer valid. A payload whose steps name every document that
//! moved has been checked against a corpus its publisher never saw. A payload
//! that leaves documents unaccounted says so by name.
//!
//! # An empty subject list is two different states, and they are told apart
//!
//! A step can name no document of this corpus because the value it renames is
//! one nobody here uses, or because this repository's overlay already removed
//! it. [`Accounted::declared`] is the difference. The second is why a step whose
//! source this repository does not hold is reported and never refused: the
//! consumer's old taxonomy is the base under its own overlays, so a step that is
//! right for the publisher can be vacuous here.
//!
//! # Two taxonomies, and the source half is held against both
//!
//! [`Accounted::declared`] reads the taxonomy this repository *takes*, which is
//! the one every `from` of the payload was written against.
//! [`Accounted::stands`] reads the other one: the candidate, resolved under this
//! repository's own selection and overlays, which is the taxonomy an adopter
//! holds after the upgrade. A step whose `from` that taxonomy still declares is
//! a step that did not happen for this consumer.
//!
//! `taxonomy publish` may not refuse such a step and this end must
//! ([#388](https://github.com/headwater-ai/headwater/issues/388)). A bundle is
//! add-only, so a value the base declares is declared under every selection, and
//! a value only a bundle declares moved for the consumers who selected that
//! bundle and for no other. The publisher holds one taxonomy and cannot state
//! the condition; this end holds both and reads it.

use headwater_census::census::Census;
use headwater_check::paint::{paint, ColorMode, Role};
use headwater_resolve::migration::{declares, Payload, Step, Subject};
use headwater_resolve::{Adopted, Resolution};
use headwater_yaml::json::Json;
use std::collections::BTreeSet;

/// The sentence a report states about a step whose source the taxonomy this
/// artifact gives this repository still declares.
///
/// Here rather than at each caller, because `taxonomy diff` and
/// `taxonomy migrate` both say it and two spellings of one condition would read
/// as two conditions.
pub const STANDS: &str = "the taxonomy this artifact gives this repository still declares the old \
                          value, so this step does not complete here";

/// Whether the taxonomy this artifact gives *this* consumer still declares the
/// value a step says moved.
///
/// Two readings and not one, and the second was measured rather than reasoned
/// to. [`headwater_resolve::migration::declares`] over the resolved candidate is
/// the first, and alone it is wrong in one direction that four committed cases
/// met at once: an `add` addressed *below* a key the new base no longer declares
/// grafts that key back into the tree, so a rename the publisher really
/// performed reads as a value that still stands. `kinds.decision.language` in an
/// adopter's overlay does exactly that to a base that renamed `decision`.
///
/// That graft is [`headwater_resolve::Founding`], the report measures it on the
/// `addressability` line, and an `overlay_address` step is the remedy for it. It
/// is a different condition from this one, so a value that no source declares
/// and an address merely created does not stand.
pub fn stands(candidate: &Resolution, subject: &Subject, from: &str) -> bool {
    if !declares(&candidate.taxonomy, subject, from) {
        return false;
    }
    // The key that holds the value. A facet value lives in a `values` list that
    // no address founds, so the key is the facet's own declaration: an overlay
    // that grafts `facets.status` back is the same graft over the same reading.
    let held = match subject {
        Subject::Kind => format!("kinds.{from}"),
        Subject::FacetValue { facet } => format!("facets.{facet}"),
        Subject::OverlayAddress => from.to_string(),
    };
    !candidate.founded.iter().any(|founding| {
        held == founding.founds || held.starts_with(&format!("{}.", founding.founds))
    })
}

/// One payload, against one corpus.
#[derive(Clone, Debug)]
pub struct Accounting {
    pub at: String,
    pub from: String,
    pub to: String,
    pub steps: Vec<Accounted>,
    /// Every document that a dimension reports as moved and that no step of
    /// this payload names.
    pub unaccounted: Vec<String>,
    /// How many documents moved in all, which is the denominator of the line
    /// above.
    pub moved: usize,
}

/// One step, against one corpus.
#[derive(Clone, Debug)]
pub struct Accounted {
    /// What the step moves. The noun a report counts subjects in is fixed by
    /// it, and a second table of nouns beside the enum would be a place for the
    /// two to disagree.
    pub subject: Subject,
    /// How the payload names the step.
    pub at: String,
    pub how: String,
    pub remedies: &'static [&'static str],
    /// The documents of this corpus the step names.
    pub subjects: BTreeSet<String>,
    /// Whether the taxonomy this repository takes declares the value at all.
    pub declared: bool,
    /// Whether the taxonomy this artifact gives *this* repository still
    /// declares the value. See the module comment.
    pub stands: bool,
    pub task: Option<String>,
    pub because: String,
}

/// Account one payload against one corpus.
///
/// `moved` is the union of the sets that [`crate::classification`] and
/// [`crate::instance_validity`] answered with. Those two are the dimensions
/// that a subject names, and both answer at the grain of one document. So this
/// function performs no comparison of its own and cannot disagree with the
/// dimensions it prints under.
pub fn account(
    payload: &Payload,
    census: &Census,
    overlay: &Adopted,
    declares: impl Fn(&Step) -> bool,
    stands: impl Fn(&Step) -> bool,
    moved: &BTreeSet<String>,
) -> Accounting {
    let steps: Vec<Accounted> = payload
        .steps
        .iter()
        .map(|step| Accounted {
            subject: step.subject.clone(),
            at: step.at(),
            how: step.apply.sentence(),
            remedies: step.subject.remedies(),
            subjects: crate::subjects(step, census, overlay),
            declared: declares(step),
            stands: stands(step),
            task: step.apply.task().map(str::to_string),
            because: step.because.clone(),
        })
        .collect();

    // Only the document subjects, because `moved` is a set of document paths
    // and an overlay entry is not one. A key that could never match would not
    // change the answer, and it would make the denominator below read as
    // though it counted two kinds of thing.
    let named: BTreeSet<&String> = steps
        .iter()
        .filter(|step| !step.subject.addressed())
        .flat_map(|step| step.subjects.iter())
        .collect();
    Accounting {
        at: payload.at.clone(),
        from: payload.from.clone(),
        to: payload.to.clone(),
        unaccounted: moved
            .iter()
            .filter(|path| !named.contains(path))
            .cloned()
            .collect(),
        moved: moved.len(),
        steps,
    }
}

impl Accounting {
    /// How many steps the engine applies with no judgment.
    pub fn mechanical(&self) -> usize {
        self.steps.iter().filter(|step| step.task.is_none()).count()
    }

    /// Whether every document that moved lies under a step.
    pub fn complete(&self) -> bool {
        self.unaccounted.is_empty()
    }

    /// The account a reader meets, in the palette of HW-DR-0045. No cell here
    /// is padded, so no escape byte can shift a column.
    pub fn render(&self, mode: ColorMode) -> String {
        let mut out = String::new();
        out.push_str(&format!(
            "\n{}  {}, from {} to {}\n",
            paint(Role::Heading, "migration payload", mode),
            self.at,
            self.from,
            self.to
        ));
        out.push_str(&format!(
            "  {} step{}, {} mechanical and {} judgment-bearing\n",
            self.steps.len(),
            match self.steps.len() {
                1 => "",
                _ => "s",
            },
            self.mechanical(),
            self.steps.len() - self.mechanical()
        ));
        for step in &self.steps {
            out.push_str(&format!("\n  {}\n", paint(Role::Path, &step.at, mode)));
            out.push_str(&format!("    {}\n", step.how));
            out.push_str(&format!("    remedies {}\n", step.remedies.join(", ")));
            out.push_str(&format!("    {}\n", step.reach()));
            if let Some(task) = &step.task {
                out.push_str(&format!(
                    "    task  {}\n",
                    paint(Role::Obligation, task, mode)
                ));
            }
            out.push_str(&format!("    why   {}\n", step.because));
        }
        out.push('\n');
        match self.complete() {
            true => out.push_str(&format!(
                "  {} of the {} documents a dimension reports as moved lie under a step of \
                 this payload\n",
                self.moved - self.unaccounted.len(),
                self.moved
            )),
            false => {
                out.push_str(&format!(
                    "  {} of the {} documents a dimension reports as moved lie under no step \
                     of this payload\n",
                    self.unaccounted.len(),
                    self.moved
                ));
                for path in &self.unaccounted {
                    out.push_str(&format!("    {}\n", paint(Role::Path, path, mode)));
                }
            }
        }
        out
    }
}

impl Accounted {
    /// What this step reaches in this corpus, as one sentence.
    ///
    /// Four sentences rather than a count, because zero has two meanings and a
    /// consumer acts differently on each. See the module comment.
    ///
    /// The vacuous arm stays first. A step whose source this repository never
    /// held migrates nothing here whatever the artifact declares, and that is a
    /// weaker statement than the one below it rather than a competing one.
    /// [`Accounted::stands`] comes next, ahead of both counts, because a step
    /// that did not happen for this consumer is what a reader acts on first: the
    /// count of documents under it is the size of the damage rather than the
    /// reason.
    pub fn reach(&self) -> String {
        match (self.declared, self.stands, self.subjects.len()) {
            (false, _, _) => "the taxonomy this repository takes declares no such value, so this \
                              step migrates nothing here"
                .to_string(),
            (true, true, 0) => STANDS.to_string(),
            (true, true, count) => format!("{STANDS}, and {}", self.subject.reached(count)),
            (true, false, 0) => self.subject.reached_nothing().to_string(),
            (true, false, count) => self.subject.reached(count),
        }
    }
}

impl Accounting {
    /// The same account as one JSON value, for `taxonomy diff --json`.
    ///
    /// Every member is present on every run, and an empty list is `[]`. A
    /// consumer that reads a missing member cannot tell an empty account from a
    /// writer that did not know the member exists.
    pub fn document(&self) -> Json {
        Json::object([
            ("at", Json::string(self.at.clone())),
            ("from", Json::string(self.from.clone())),
            ("to", Json::string(self.to.clone())),
            ("moved", Json::Raw(self.moved.to_string())),
            (
                "steps",
                Json::Array(self.steps.iter().map(Accounted::document).collect()),
            ),
            ("unaccounted", strings(self.unaccounted.iter())),
        ])
    }
}

impl Accounted {
    /// One step as a JSON value. `reach` is the sentence the text report
    /// prints for the step, so a consumer reads the same verdict a person does.
    fn document(&self) -> Json {
        Json::object([
            ("at", Json::string(self.at.clone())),
            ("subject", Json::string(self.subject.name())),
            ("how", Json::string(self.how.clone())),
            (
                "remedies",
                Json::Array(
                    self.remedies
                        .iter()
                        .map(|name| Json::string(*name))
                        .collect(),
                ),
            ),
            ("subjects", strings(self.subjects.iter())),
            ("declared", Json::Bool(self.declared)),
            ("stands", Json::Bool(self.stands)),
            ("reach", Json::string(self.reach())),
            (
                "task",
                match &self.task {
                    Some(task) => Json::string(task.clone()),
                    None => Json::Raw("null".to_string()),
                },
            ),
            ("because", Json::string(self.because.clone())),
        ])
    }
}

/// A list of strings as a JSON array.
fn strings<'a>(items: impl Iterator<Item = &'a String>) -> Json {
    Json::Array(items.map(|item| Json::string(item.clone())).collect())
}

/// What the two dimensions a subject names measured, as the payload reader
/// needs it.
///
/// Both halves fall out of the same two comparisons that decided the
/// dimensions, which is what [`select`] states about the denominator and holds
/// for the rules as well: a second pass over the instances could disagree with
/// the pass that decided the verdict.
#[derive(Clone, Debug, Default)]
pub struct Movement {
    /// Every document that stopped resolving to its kind or stopped
    /// validating, which is the denominator a payload is accounted against.
    pub documents: BTreeSet<String>,
    /// The rules whose instances stopped agreeing. Empty where a document was
    /// reclassified, because a `classification` break is keyed by a path and
    /// names no rule.
    pub rules: BTreeSet<String>,
}

/// The one rule a break can consist entirely of and still be unreachable by any
/// step of the migration vocabulary.
///
/// [Distribution and federation](../../../../docs/spec/distribution-and-federation.md) (*The migration payload*) declares three subjects — a facet value, a
/// kind, and an overlay address — and each one names an old thing that a step
/// moves. A facet that became required names no old thing: the documents never
/// carried the facet, so there is no value for a step to move and no address
/// that changed. See [`headwater_resolve::migration::Subject`].
pub const FACET_REQUIRED: &str = "facet.required.missing";

/// Whether every rule that broke is one no step of the vocabulary reaches.
///
/// Non-empty is required, and it is the whole reason this is a function rather
/// than an `iter().all()` at the call site: `all` answers `true` for an empty
/// set, and a dimension that broke on nothing is not a break this sentence
/// should describe.
pub fn unreachable_by_a_step(broken: &BTreeSet<String>) -> bool {
    !broken.is_empty() && broken.iter().all(|rule| rule == FACET_REQUIRED)
}

/// One payload the artifact carries, as the selection for one upgrade read it.
///
/// In the order the artifact lists its payloads, because the text report
/// prints them in that order and the JSON form is the same reading.
#[derive(Clone, Debug)]
pub enum Carried {
    /// A payload whose version range this engine cannot read, so nothing
    /// selected it. `why` is the range reader's own sentence.
    Unread { at: String, why: String },
    /// A payload whose range reads as if it should take a pre-release at one
    /// end of the upgrade and does not, because it names no pre-release of the
    /// same three numbers (HW-DR-0157). Nothing selected it, and `why` says
    /// which end and what to write.
    PassedOver { at: String, why: String },
    /// A payload whose range covers the upgrade, accounted against the corpus.
    Selected(Accounting),
}

/// The artifact ships no payload for an upgrade that moved documents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Missing {
    /// How many documents moved.
    pub documents: usize,
    /// Whether a step of the vocabulary could express the break. `false` where
    /// every rule that broke is [`FACET_REQUIRED`].
    pub reachable_by_a_step: bool,
}

/// What the migration payloads of an artifact say about one upgrade.
///
/// **It reports and it never gates.** The verb measures a version that nobody
/// has taken yet, and the payload is the publisher's account of what the
/// upgrade costs. A missing payload for a major upgrade is a finding a consumer
/// acts on, and [the taxonomy model](../../../../docs/spec/taxonomy-model.md#versioning-by-measured-compatibility)
/// makes it a hard failure of `migrate` rather than of the measurement that
/// precedes it.
///
/// One value, and both renderers read it. The text report and the JSON
/// document of `taxonomy diff` are two forms of one reading, so neither can
/// select a payload the other did not.
#[derive(Clone, Debug)]
pub struct Selection {
    pub from: String,
    pub to: String,
    pub carried: Vec<Carried>,
    /// `Some` where no payload covered the upgrade and documents moved.
    pub missing: Option<Missing>,
}

/// Select and account every payload an artifact carries for `from` to `to`.
///
/// **A step whose source this repository does not hold is reported, not
/// refused.** The old taxonomy a consumer holds is the base under its own
/// overlays, and an overlay may have removed the value a step renames. What is
/// refused, and at the other end where the publisher can act on it, is a step
/// whose source is still declared in the taxonomy it ships. See
/// [`headwater_resolve::migration`]. `declares` asks the taxonomy this
/// repository takes, and `stands` asks the one the artifact gives it (#388).
///
/// # When "ship a payload" is not the remedy
///
/// `moved.rules` decides which sentence [`Missing`] leads to. A break every
/// rule of which is [`FACET_REQUIRED`] is a break no step of this vocabulary
/// reaches: [distribution and federation](../../../../docs/spec/distribution-and-federation.md)
/// names three subjects, a facet that became required is none of them, and
/// there is no old value for a `facet_value` step to move. Telling a publisher
/// to ship a payload for that is telling them to write a file the format
/// cannot express, so the sentence names the route the engine does reach
/// instead — `headwater infer --write`, which derives the pair set, and
/// `headwater check`, which then reports it as migration-pending.
#[allow(clippy::too_many_arguments)]
pub fn select(
    payloads: &[Payload],
    from: &str,
    to: &str,
    census: &Census,
    overlay: &Adopted,
    declares: impl Fn(&Step) -> bool,
    stands: impl Fn(&Step) -> bool,
    moved: &Movement,
) -> Selection {
    let carried: Vec<Carried> = payloads
        .iter()
        .filter_map(|payload| match payload.covers(from, to) {
            Err(why) => Some(Carried::Unread {
                at: payload.at.clone(),
                why,
            }),
            Ok(false) => payload
                .passed_over(from, to)
                .map(|why| Carried::PassedOver {
                    at: payload.at.clone(),
                    why,
                }),
            Ok(true) => Some(Carried::Selected(account(
                payload,
                census,
                overlay,
                &declares,
                &stands,
                &moved.documents,
            ))),
        })
        .collect();
    let selected = carried
        .iter()
        .any(|entry| matches!(entry, Carried::Selected(_)));
    Selection {
        from: from.to_string(),
        to: to.to_string(),
        carried,
        missing: match selected || moved.documents.is_empty() {
            true => None,
            false => Some(Missing {
                documents: moved.documents.len(),
                reachable_by_a_step: !unreachable_by_a_step(&moved.rules),
            }),
        },
    }
}

impl Selection {
    /// The lines the text report prints below the six dimensions.
    pub fn render(&self, mode: ColorMode) -> String {
        let mut out = String::new();
        for entry in &self.carried {
            match entry {
                Carried::Unread { at, why } => out.push_str(&format!(
                    "\n{} states a version range this engine cannot read, so nothing selected it: \
                     {why}\n",
                    paint(Role::Path, at, mode)
                )),
                Carried::PassedOver { at, why } => out.push_str(&format!(
                    "\n{} was not selected: {why}\n",
                    paint(Role::Path, at, mode)
                )),
                Carried::Selected(accounting) => out.push_str(&accounting.render(mode)),
            }
        }
        if let Some(missing) = self.missing {
            let (from, to) = (&self.from, &self.to);
            let documents = format!(
                "{} document{}",
                missing.documents,
                match missing.documents {
                    1 => "",
                    _ => "s",
                }
            );
            out.push_str(&match missing.reachable_by_a_step {
                false => format!(
                    "\nthe artifact ships no migration payload for {from} to {to}, and {documents} \
                     stopped validating. No step can express this break: a facet that became \
                     required is none of the three subjects distribution and federation declares, and there is no old \
                     value for a `facet_value` step to move. `headwater infer --owner <name> \
                     --write` records the breakage as adoption debt, and `headwater check` then \
                     reports it as migration-pending\n"
                ),
                true => format!(
                    "\nthe artifact ships no migration payload for {from} to {to}, and {documents} \
                     stopped validating. The taxonomy model makes a major version ship one, unless it \
                     only turns a default on. Then no address and no value moved: correct the \
                     text, or record the errors as adoption debt with `headwater infer --owner \
                     <name> --write`\n"
                ),
            });
        }
        out
    }

    /// The four members of the `taxonomy diff --json` document this value
    /// fills: `payloads`, `unread_ranges`, `passed_over_ranges` and
    /// `missing_payload`.
    pub fn members(&self) -> [(&'static str, Json); 4] {
        let mut payloads = Vec::new();
        let mut unread = Vec::new();
        let mut passed_over = Vec::new();
        for entry in &self.carried {
            match entry {
                Carried::Unread { at, why } => unread.push(Json::object([
                    ("at", Json::string(at.clone())),
                    ("reason", Json::string(why.clone())),
                ])),
                Carried::PassedOver { at, why } => passed_over.push(Json::object([
                    ("at", Json::string(at.clone())),
                    ("reason", Json::string(why.clone())),
                ])),
                Carried::Selected(accounting) => payloads.push(accounting.document()),
            }
        }
        [
            ("payloads", Json::Array(payloads)),
            ("unread_ranges", Json::Array(unread)),
            ("passed_over_ranges", Json::Array(passed_over)),
            (
                "missing_payload",
                match self.missing {
                    None => Json::Raw("null".to_string()),
                    Some(missing) => Json::object([
                        ("documents", Json::Raw(missing.documents.to_string())),
                        (
                            "reachable_by_a_step",
                            Json::Bool(missing.reachable_by_a_step),
                        ),
                    ]),
                },
            ),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn accounting(unaccounted: Vec<String>) -> Accounting {
        Accounting {
            at: "acme/fixture@2.0.0".into(),
            from: "1.0.0".into(),
            to: "2.0.0".into(),
            steps: vec![Accounted {
                subject: Subject::Kind,
                at: "kinds.old_thing".into(),
                how: "rename to new_thing".into(),
                remedies: &["rename"],
                subjects: BTreeSet::from(["docs/a.md".to_string()]),
                declared: true,
                stands: false,
                task: Some("AD-0001".into()),
                because: "the kind was renamed".into(),
            }],
            moved: 1 + unaccounted.len(),
            unaccounted,
        }
    }

    /// The palette a migration account reaches, a substring per role under
    /// [`ColorMode::Ansi`]. A same-package publish carries no payload, so the
    /// pty case in `tools/engine/color-fixtures.sh` never reaches this
    /// renderer, and this table is what holds it.
    #[test]
    fn each_line_reaches_the_role_the_palette_gives_it() {
        struct Case {
            what: &'static str,
            contains: &'static str,
        }
        let cases = [
            Case {
                what: "the section opens on a heading, bold in the default color",
                contains: "\n\u{1b}[1mmigration payload\u{1b}[0m  acme/fixture@2.0.0",
            },
            Case {
                what: "where a step is is a path, cyan",
                contains: "\n  \u{1b}[36mkinds.old_thing\u{1b}[0m\n",
            },
            Case {
                what: "a step's task is an obligation, magenta",
                contains: "    task  \u{1b}[35mAD-0001\u{1b}[0m\n",
            },
            Case {
                what: "a document no step names is a path, cyan",
                contains: "    \u{1b}[36mdocs/b.md\u{1b}[0m\n",
            },
        ];
        let painted = accounting(vec!["docs/b.md".into()]).render(ColorMode::Ansi);
        for case in cases {
            assert!(
                painted.contains(case.contains),
                "{}: no `{}` in\n{}",
                case.what,
                case.contains.escape_debug(),
                painted.escape_debug()
            );
        }
    }

    /// `Plain` writes not one escape byte, in either arm of the account.
    #[test]
    fn plain_mode_writes_no_escape_sequence() {
        for unaccounted in [Vec::new(), vec!["docs/b.md".to_string()]] {
            let rendered = accounting(unaccounted).render(ColorMode::Plain);
            assert!(!rendered.contains('\u{1b}'), "{}", rendered.escape_debug());
        }
    }
}
