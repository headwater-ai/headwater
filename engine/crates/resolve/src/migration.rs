// SPDX-License-Identifier: Apache-2.0
//! The migration payload a major version ships, and what a publisher may not
//! ship in one.
//!
//! [The taxonomy model](../../../../docs/spec/taxonomy-model.md#versioning-by-measured-compatibility):
//! "A major version ships a **migration payload**: machine-readable steps that
//! declare what moved, what was renamed, and what must be re-stated. The steps
//! are split into what the engine can apply mechanically and what needs human
//! or agent judgment." [Distribution and federation](../../../../docs/spec/distribution-and-federation.md#the-migration-payload)
//! states the form. This module reads it.
//!
//! # The split runs through a step, and no field declares which side it is on
//!
//! The obvious shape is a rename map with a list of judgment tasks beside it,
//! and it is wrong. [The schema-format walkthrough](../../../../docs/evaluations/schema-format-walkthrough.md)
//! found the case that breaks it: one old value maps to a *set* of new ones, and
//! the author chooses. That step is a rename in every respect except the one
//! that decides whether a program may apply it. So the split is per step, and it
//! is derived from the target list rather than declared beside it.
//!
//! [`Application`] is where that lives. One target is mechanical, two or more
//! are a closed choice, and none is a re-statement. A publisher cannot write a
//! step that claims to be mechanical and offers a choice, because there is no
//! field in which to make the claim.
//!
//! # A task on a mechanical step is refused rather than dropped
//!
//! [`Application::Mechanical`] carries no task, so a `task:` beside a single
//! target has nowhere to go. To drop it would be the defect this whole issue is
//! about — a key a publisher wrote and a consumer never saw — so it is refused
//! and the message names both halves.
//!
//! # The two ends of the wire check different halves, and neither can check both
//!
//! **The publisher can check its own taxonomy and not the one it came from.**
//! [`holds`] is that check: a step whose source is still declared in the
//! taxonomy being published renames nothing, and a step whose target is not
//! declared there renames a value into a taxonomy that has no such value. Both
//! are defects the publisher can act on before the digest is taken.
//!
//! **"The taxonomy being published" is a set, and the two halves read its two
//! ends.** A package with bundles ships one taxonomy for each selection a
//! consumer makes, so [`holds`] takes a [`Scope`] rather than one tree. The
//! target half is held against the widest end, the base with every bundle,
//! because a value some selection can hold is a value this artifact can hold and
//! only a target no selection can hold is a defect. The source half is held
//! against the narrowest end, the base alone, because a consumer may select no
//! bundle and a bundle is add-only, so a value the base declares is declared
//! under every selection and a step naming it moved for nobody. A source that
//! only a bundle declares moved for the consumers who selected that bundle and
//! for no other, and a step carries no grammar for that condition, so this end
//! neither refuses it nor certifies it and `taxonomy diff` is where it is
//! reported ([#388](https://github.com/headwater-ai/headwater/issues/388)).
//! Widening the source half as well would refuse the migration
//! [distribution and federation](../../../../docs/spec/distribution-and-federation.md#the-migration-payload)
//! most expects: content moving out of the base and into a bundle, stated to
//! base-only consumers as a re-statement.
//!
//! **The consumer can check the taxonomy it holds and not the publisher's.** Its
//! reading of the old side is the base under *its own* overlays, and an overlay
//! may legitimately have removed the value a step names. So a step that names
//! nothing this repository holds is reported by `taxonomy diff` and never
//! refused: for that consumer the step is vacuous rather than wrong.

use crate::error::{ResolveError, ResolveErrorKind};
use crate::release;
use headwater_yaml::Mapping;
use std::path::{Path, PathBuf};

/// The format of a payload file. A reader that meets any other token refuses
/// rather than guessing, on the terms the lock, the release record and the
/// conformance rule set all take. It compares and never orders, so it says
/// nothing about which of the two came first.
pub const FORMAT: u32 = 1;

/// The manifest key under `contents` that points at the payload directory.
pub const CONTENTS_KEY: &str = "migrations";

/// What the old name of a step names.
///
/// Closed, and each arm fixes the compatibility dimension the step is a remedy
/// for. The mapping belongs to the engine and no payload may vary it: a
/// `remedies:` key a publisher wrote would be an assertion, and this issue is
/// about the difference between a claim and a thing a run can check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Subject {
    /// One value of one facet. Every document carrying the value is a subject.
    FacetValue { facet: String },
    /// One kind. Every document the census typed as it is a subject.
    Kind,
    /// One address into the taxonomy. Every operation of the adopter's overlay
    /// whose own address is that path, or lies under it, is a subject.
    ///
    /// The subject whose `from` is a path rather than a value, and the only one
    /// that names nothing in the corpus. See the module comment.
    OverlayAddress,
}

impl Subject {
    /// The names a payload may write, in the message that refuses another one.
    pub const NAMES: [&'static str; 3] = ["facet_value", "kind", "overlay_address"];

    pub fn name(&self) -> &'static str {
        match self {
            Subject::FacetValue { .. } => "facet_value",
            Subject::Kind => "kind",
            Subject::OverlayAddress => "overlay_address",
        }
    }

    /// Whether the `from` and every `to` of a step over this subject is an
    /// address rather than a value.
    pub fn addressed(&self) -> bool {
        matches!(self, Subject::OverlayAddress)
    }

    /// What a report says one step reaches, for a count it was handed.
    ///
    /// Here rather than in the report, because the noun is fixed by the subject
    /// and a second table of nouns beside this enum would be a place for the
    /// two to disagree. `count` of zero is the caller's to phrase: an empty
    /// reach has two meanings and only the caller knows which.
    pub fn reached(&self, count: usize) -> String {
        match (self, count) {
            (Subject::OverlayAddress, 1) => {
                "1 entry of this repository's overlay is addressed at or under it".to_string()
            }
            (Subject::OverlayAddress, count) => {
                format!("{count} entries of this repository's overlay are addressed at or under it")
            }
            (_, 1) => "1 document of this corpus carries the old value".to_string(),
            (_, count) => format!("{count} documents of this corpus carry the old value"),
        }
    }

    /// What a report says a step with no subject in this repository reaches.
    pub fn reached_nothing(&self) -> &'static str {
        match self {
            Subject::OverlayAddress => {
                "no entry of this repository's overlay is addressed at or under it, so this step \
                 is a no-op here"
            }
            _ => "no document of this corpus carries the old value, so this step is a no-op here",
        }
    }

    /// The dimensions of [the taxonomy model](../../../../docs/spec/taxonomy-model.md#versioning-by-measured-compatibility)
    /// that a step over this subject is a remedy for.
    ///
    /// A facet value names two because [the taxonomy model](../../../../docs/spec/taxonomy-model.md) rules that one contains the
    /// other: "a broken `instance_validity` breaks `consequence` too". A kind
    /// names one, because whether a kind rename also stops a document
    /// validating depends on the facet requirements of the two kinds, and the
    /// payload does not know them.
    pub fn remedies(&self) -> &'static [&'static str] {
        match self {
            Subject::FacetValue { .. } => &["instance_validity", "consequence"],
            Subject::Kind => &["classification"],
            Subject::OverlayAddress => &["addressability"],
        }
    }

    /// How a reader of a report names the thing this step moved.
    pub fn at(&self, value: &str) -> String {
        match self {
            Subject::FacetValue { facet } => format!("{facet}/{value}"),
            Subject::Kind | Subject::OverlayAddress => value.to_string(),
        }
    }
}

/// How a step is applied, derived from the target list and never declared.
///
/// [`Application::over`] is the only constructor, so a state in which a step
/// offers two targets and claims to be mechanical cannot be built.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Application {
    /// Exactly one target. The engine applies it and nobody is asked anything.
    Mechanical { to: String },
    /// Two or more targets. The author settles it per subject, out of a set the
    /// publisher closed.
    Choice { among: Vec<String>, task: String },
    /// No target. Nothing replaces the old value and the subject is re-stated,
    /// which is [the taxonomy model](../../../../docs/spec/taxonomy-model.md)'s third category.
    Restatement { task: String },
}

impl Application {
    /// The one route in. `task` is what the payload declared, and it is
    /// [`Option`] rather than a string so that "no task" and "an empty task"
    /// are two different refusals.
    pub fn over(targets: Vec<String>, task: Option<String>) -> Result<Application, String> {
        match (targets.len(), task) {
            (1, Some(_)) => Err(
                "a step with one target applies with no judgment, and the `task` \
                                 beside it names a question that nothing would ever ask. Drop one \
                                 of the two"
                    .to_string(),
            ),
            (1, None) => Ok(Application::Mechanical {
                to: targets.into_iter().next().expect("one target"),
            }),
            (0, None) => Err(
                "a step with no target states that nothing replaces the old value, \
                              so the author has to re-state the subject. That needs a `task` \
                              saying what to re-state"
                    .to_string(),
            ),
            (0, Some(task)) => Ok(Application::Restatement { task }),
            (_, None) => Err(
                "a step with more than one target leaves a choice the author \
                              settles, and a choice with no `task` beside it is a question \
                              nobody was asked. Add `task`"
                    .to_string(),
            ),
            (_, Some(task)) => Ok(Application::Choice {
                among: targets,
                task,
            }),
        }
    }

    /// Whether the engine can apply this step with no judgment.
    pub fn mechanical(&self) -> bool {
        matches!(self, Application::Mechanical { .. })
    }

    /// Every value this step can put in place of the old one. Empty for a
    /// re-statement, which is the state that says nothing replaces it.
    pub fn targets(&self) -> &[String] {
        match self {
            Application::Mechanical { to } => std::slice::from_ref(to),
            Application::Choice { among, .. } => among,
            Application::Restatement { .. } => &[],
        }
    }

    /// The question the author settles, where there is one.
    pub fn task(&self) -> Option<&str> {
        match self {
            Application::Mechanical { .. } => None,
            Application::Choice { task, .. } | Application::Restatement { task } => Some(task),
        }
    }

    /// One line a reader acts on.
    pub fn sentence(&self) -> String {
        match self {
            Application::Mechanical { to } => format!("mechanical, and it becomes `{to}`"),
            Application::Choice { among, .. } => format!(
                "a closed choice the author settles, among {}",
                among
                    .iter()
                    .map(|value| format!("`{value}`"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Application::Restatement { .. } => {
                "a re-statement, and nothing replaces the old value".to_string()
            }
        }
    }
}

/// One step of a payload.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub subject: Subject,
    /// The value that moved, as the old taxonomy declared it.
    pub from: String,
    pub apply: Application,
    /// Why the publisher moved it. Required, on the terms an exclusion states a
    /// reason: a step with no reason is a rewrite of somebody's corpus with a
    /// configuration file in front of it.
    pub because: String,
}

impl Step {
    /// How a report names this step.
    pub fn at(&self) -> String {
        format!("{} {}", self.subject.name(), self.subject.at(&self.from))
    }
}

/// One payload file: the transition it is for, and the steps it carries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Payload {
    /// The path it was read from, as a reader of the artifact would write it.
    pub at: String,
    /// The versions this payload migrates from, as a range.
    pub from: String,
    /// The versions it migrates to, as a range.
    pub to: String,
    pub steps: Vec<Step>,
}

impl Payload {
    /// Whether this payload is the one for a move between two versions.
    ///
    /// Both ends are ranges read by [`release::satisfies`], which is the one
    /// piece of version arithmetic this engine has. A second reading of a
    /// version string here could disagree with the one `requires_engine` and
    /// `--to` are read by.
    ///
    /// # Why the two ranges are not the whole predicate
    ///
    /// The two ranges say which versions the steps were written against, and
    /// nothing makes them disjoint: `from: ">=1 <3"` with `to: ">=2 <3"` is a
    /// sound thing to publish. Read one against each end alone, and such a
    /// payload holds for a move from a version to itself and for a move down,
    /// because `2.5.0` satisfies both ranges. A migration runs forward only,
    /// so the relation between the two arguments is part of the question.
    ///
    /// # Why the ranges are read first
    ///
    /// [`release::satisfies`] parses its version argument, so an `Err` it
    /// returns names the range the version failed under, which names the file
    /// a caller has to edit. `headwater_compat::migrate::transition` relies on
    /// that: it lets an unreadable version through so that this predicate
    /// owns the message. Reading the order first would refuse the same string
    /// with a message that names no file. A version that reached the relation
    /// therefore parses, but this propagates rather than unwraps, because a
    /// panic is not the refusal a publisher can act on.
    pub fn covers(&self, from: &str, to: &str) -> Result<bool, String> {
        if !(release::satisfies(&self.from, from)? && release::satisfies(&self.to, to)?) {
            return Ok(false);
        }
        let (to, from) = (release::Version::read(to)?, release::Version::read(from)?);
        Ok(to.precedence(&from).is_gt())
    }

    /// Why this payload does not cover a move that its two ranges read as if
    /// they should take, or `None`.
    ///
    /// A pre-release satisfies only a range that names one of its three
    /// numbers, so a payload `to: ">=5 <6"` does not cover a move to
    /// `5.10.1-acme.1`. [`Payload::covers`] answers `false` there, which reads
    /// the same as a payload for another upgrade, so each caller prints this
    /// sentence too.
    pub fn passed_over(&self, from: &str, to: &str) -> Option<String> {
        let mut why = Vec::new();
        for (end, range, version) in [("from", &self.from, from), ("to", &self.to, to)] {
            if release::satisfies(range, version).ok()? {
                continue;
            }
            let note = release::unnamed_pre_release(range, version)?;
            why.push(format!("its `{end}` range does not take {version}. {note}"));
        }
        let forward = release::Version::read(to)
            .ok()?
            .precedence(&release::Version::read(from).ok()?)
            .is_gt();
        (forward && !why.is_empty()).then(|| why.join(". Also, "))
    }
}

/// What a payload refuses to be read as.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PayloadError {
    /// The declared directory is not one, or is not there.
    NoDirectory {
        at: String,
        why: String,
    },
    /// The declared path climbs out of the package that names it.
    Leaves {
        at: String,
    },
    Unreadable {
        at: String,
        why: String,
    },
    Malformed {
        at: String,
        what: String,
    },
    /// The declared `format` token is not the one this engine reads. The reader
    /// compares the trimmed token to [`FORMAT`] for inequality and never orders
    /// the two, so this variant carries a mismatch and no direction: a payload
    /// at an earlier format, one at a later format, and a token that is not a
    /// number at all all arrive here. No engine need have written any of them.
    /// The message therefore says which token was found and which one this
    /// engine wants, and names no author.
    Format {
        at: String,
        found: String,
    },
    /// A step that names a subject outside the closed set.
    Subject {
        at: String,
        found: String,
    },
    /// A step whose target list and task do not make a legal application.
    Application {
        at: String,
        step: String,
        why: String,
    },
    /// A step over an overlay address that names something that is not one.
    Address {
        at: String,
        step: String,
        found: String,
        why: String,
    },
    /// A version range this engine cannot read.
    Range {
        at: String,
        range: String,
        why: String,
    },
    /// The payload does not carry the version it was published in.
    NotThisVersion {
        at: String,
        to: String,
        version: String,
    },
    /// The payload claims to migrate away from the version it was published in.
    FromItself {
        at: String,
        from: String,
        version: String,
    },
    /// A step whose source is still declared by the base of the package being
    /// published.
    ///
    /// Held against the base alone, which is [`Scope::base`]. A consumer may
    /// select no bundle, so the base is the least any consumer resolves, and a
    /// bundle is add-only, so a value the base declares is declared under every
    /// selection. Base-declared therefore means "moved for nobody", which is
    /// what this refusal says. A value only a bundle declares moved for the
    /// consumers who selected that bundle and for no other, and a step states no
    /// condition, so this end neither refuses it nor certifies it.
    SourceStands {
        at: String,
        step: String,
        subject: &'static str,
    },
    /// A step whose target no selection of the package being published declares.
    ///
    /// Held against [`Scope::shipped`], the base with every bundle. A value some
    /// selection can hold is a value this artifact can hold, so the refusal is
    /// for a target that no selection can hold at all.
    TargetAbsent {
        at: String,
        step: String,
        target: String,
        subject: &'static str,
    },
}

impl PayloadError {
    /// The file the refusal is about.
    pub fn at(&self) -> &str {
        match self {
            PayloadError::NoDirectory { at, .. }
            | PayloadError::Leaves { at }
            | PayloadError::Unreadable { at, .. }
            | PayloadError::Malformed { at, .. }
            | PayloadError::Format { at, .. }
            | PayloadError::Subject { at, .. }
            | PayloadError::Application { at, .. }
            | PayloadError::Address { at, .. }
            | PayloadError::Range { at, .. }
            | PayloadError::NotThisVersion { at, .. }
            | PayloadError::FromItself { at, .. }
            | PayloadError::SourceStands { at, .. }
            | PayloadError::TargetAbsent { at, .. } => at,
        }
    }
}

impl std::fmt::Display for PayloadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PayloadError::NoDirectory { at, why } => write!(
                f,
                "`contents.{CONTENTS_KEY}` names `{at}`, and there is no directory to read there: \
                 {why}"
            ),
            PayloadError::Leaves { at } => write!(
                f,
                "`contents.{CONTENTS_KEY}` names `{at}`, which climbs out of the package that \
                 declares it. A payload outside the package is one the artifact would not carry, \
                 and a consumer would then hold a migration nobody shipped"
            ),
            PayloadError::Unreadable { at, why } => write!(f, "{at} does not read: {why}"),
            PayloadError::Malformed { at, what } => write!(f, "{at} is malformed: {what}"),
            PayloadError::Format { at, found } => write!(
                f,
                "{at} declares format {found} and this engine reads {FORMAT}"
            ),
            PayloadError::Subject { at, found } => write!(
                f,
                "{at} declares a step over `{found}`, and a step names one of {}",
                Subject::NAMES.join(", ")
            ),
            PayloadError::Application { at, step, why } => write!(f, "{at}, at {step}: {why}"),
            PayloadError::Address {
                at,
                step,
                found,
                why,
            } => write!(
                f,
                "{at}, at {step}: `{found}` is not an address into a taxonomy, and an \
                 `overlay_address` step moves one: {why}"
            ),
            PayloadError::Range { at, range, why } => write!(
                f,
                "{at} states the version range `{range}`, which this engine cannot read: {why}"
            ),
            PayloadError::NotThisVersion { at, to, version } => {
                write!(
                    f,
                    "{at} migrates to `{to}` and this publishes {version}. A payload the artifact \
                     carries and the artifact's own version does not answer to is a payload no \
                     consumer of this release would ever select"
                )?;
                match release::unnamed_pre_release(to, version) {
                    Some(note) => write!(f, ". {note}"),
                    None => Ok(()),
                }
            }
            PayloadError::FromItself { at, from, version } => write!(
                f,
                "{at} migrates from `{from}`, which admits {version}, the version this publishes. \
                 A payload cannot migrate a corpus away from the release that carries it"
            ),
            PayloadError::SourceStands { at, step, subject } => write!(
                f,
                "{at}, at {step}: the taxonomy this publishes still declares that {subject}, so \
                 the step renames something that did not move"
            ),
            PayloadError::TargetAbsent {
                at,
                step,
                target,
                subject,
            } => write!(
                f,
                "{at}, at {step}: neither the taxonomy this publishes nor any bundle it ships \
                 declares a {subject} `{target}`, so the step renames a value into a taxonomy \
                 that no selection of this package can hold"
            ),
        }
    }
}

/// Every payload a package ships, in path order.
///
/// `Ok(vec![])` where the manifest declares no `contents.migrations`, which is
/// the ordinary state of a package that has published no major version. Every
/// other absence is a refusal: a declared directory that is not there is a claim
/// the publisher made and the artifact does not carry.
pub fn at(directory: &Path, manifest: &Mapping) -> Result<Vec<Payload>, Vec<PayloadError>> {
    let Some(declared) = manifest
        .get("contents")
        .and_then(|node| node.value.as_map())
        .and_then(|contents| contents.get(CONTENTS_KEY))
        .and_then(|node| node.value.as_scalar())
        .map(|scalar| scalar.text.clone())
    else {
        return Ok(Vec::new());
    };

    if Path::new(&declared)
        .components()
        .any(|part| part == std::path::Component::ParentDir)
        || Path::new(&declared).is_absolute()
    {
        return Err(vec![PayloadError::Leaves { at: declared }]);
    }

    let root = directory.join(&declared);
    let mut files: Vec<PathBuf> = match std::fs::read_dir(&root) {
        Ok(entries) => entries
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("yml"))
            .collect(),
        Err(error) => {
            return Err(vec![PayloadError::NoDirectory {
                at: declared,
                why: error.to_string(),
            }])
        }
    };
    files.sort();

    let mut payloads = Vec::new();
    let mut refusals = Vec::new();
    for file in files {
        let name = format!(
            "{}/{}",
            declared.trim_end_matches('/'),
            file.file_name()
                .and_then(|name| name.to_str())
                .unwrap_or_default()
        );
        match std::fs::read_to_string(&file) {
            Err(error) => refusals.push(PayloadError::Unreadable {
                at: name,
                why: error.to_string(),
            }),
            Ok(text) => match read(&text, &name) {
                Ok(payload) => payloads.push(payload),
                Err(mut errors) => refusals.append(&mut errors),
            },
        }
    }
    match refusals.is_empty() {
        true => Ok(payloads),
        false => Err(refusals),
    }
}

/// Read one payload file.
pub fn read(text: &str, at: &str) -> Result<Payload, Vec<PayloadError>> {
    let malformed = |what: &str| {
        vec![PayloadError::Malformed {
            at: at.to_string(),
            what: what.to_string(),
        }]
    };

    let loaded = headwater_yaml::load(text).map_err(|errors| {
        vec![PayloadError::Unreadable {
            at: at.to_string(),
            why: headwater_yaml::error::render(&errors),
        }]
    })?;
    let root = loaded
        .value
        .as_map()
        .ok_or_else(|| malformed("the root is not a mapping"))?;
    let header = root
        .get("migration")
        .and_then(|node| node.value.as_map())
        .ok_or_else(|| malformed("no `migration` block, so nothing says what this migrates"))?;

    let format = text_of(header, "format").unwrap_or_else(|| FORMAT.to_string());
    if format.trim() != FORMAT.to_string() {
        return Err(vec![PayloadError::Format {
            at: at.to_string(),
            found: format,
        }]);
    }

    let from = text_of(header, "from")
        .ok_or_else(|| malformed("`migration.from` names the versions this migrates from"))?;
    let to = text_of(header, "to")
        .ok_or_else(|| malformed("`migration.to` names the versions this migrates to"))?;
    for range in [&from, &to] {
        if let Err(why) = release::satisfies(range, "0.0.0") {
            return Err(vec![PayloadError::Range {
                at: at.to_string(),
                range: range.clone(),
                why,
            }]);
        }
    }

    let declared = root
        .get("steps")
        .and_then(|node| node.value.as_seq())
        .ok_or_else(|| {
            malformed("no `steps` sequence, and a payload with no step migrates nothing")
        })?;
    if declared.is_empty() {
        return Err(malformed(
            "`steps` is empty, and a payload that moves nothing is a file a consumer would apply \
             and learn nothing from",
        ));
    }

    let mut steps = Vec::new();
    let mut refusals = Vec::new();
    for node in declared {
        let Some(entry) = node.value.as_map() else {
            refusals.append(&mut malformed("a step is a mapping"));
            continue;
        };
        match step(entry, at) {
            Ok(built) => steps.push(built),
            Err(mut errors) => refusals.append(&mut errors),
        }
    }
    match refusals.is_empty() {
        true => Ok(Payload {
            at: at.to_string(),
            from,
            to,
            steps,
        }),
        false => Err(refusals),
    }
}

fn step(entry: &Mapping, at: &str) -> Result<Step, Vec<PayloadError>> {
    let malformed = |what: String| {
        vec![PayloadError::Malformed {
            at: at.to_string(),
            what,
        }]
    };

    let named = text_of(entry, "subject")
        .ok_or_else(|| malformed("a step names the `subject` it moves".to_string()))?;
    let facet = text_of(entry, "facet");
    let subject = match (named.as_str(), facet) {
        ("facet_value", Some(facet)) => Subject::FacetValue { facet },
        ("facet_value", None) => {
            return Err(malformed(
                "a `facet_value` step names the `facet` the value belongs to".to_string(),
            ))
        }
        ("kind", None) => Subject::Kind,
        ("overlay_address", None) => Subject::OverlayAddress,
        ("kind" | "overlay_address", Some(facet)) => {
            return Err(malformed(format!(
                "a `{named}` step names no facet, and this one declares `facet: {facet}`. A key \
                 this engine read and dropped is what a payload exists to stop"
            )))
        }
        (other, _) => {
            return Err(vec![PayloadError::Subject {
                at: at.to_string(),
                found: other.to_string(),
            }])
        }
    };

    let from = text_of(entry, "from")
        .ok_or_else(|| malformed("a step names the `from` value that moved".to_string()))?;

    // `to` is required and an empty sequence is legal. The two are different
    // statements: an absent key is a publisher who did not say, and `to: []` is
    // a publisher who said that nothing replaces the value. An `unwrap_or_default`
    // here would read the first as the second.
    let targets = entry
        .get("to")
        .ok_or_else(|| {
            malformed(
                "a step names `to`, and `to: []` is how a step says that nothing replaces the old \
                 value. An absent key is a publisher who did not say"
                    .to_string(),
            )
        })?
        .value
        .as_seq()
        .ok_or_else(|| malformed("`to` is a sequence, even where it holds one value".to_string()))?
        .iter()
        .map(|item| {
            item.value
                .as_scalar()
                .map(|scalar| scalar.text.clone())
                .ok_or_else(|| malformed("a `to` entry is a scalar".to_string()))
        })
        .collect::<Result<Vec<String>, Vec<PayloadError>>>()?;

    // A step over an address writes a path and never a value, and a path that
    // does not parse is a rewrite of somebody's overlay into a key nothing can
    // address. Both ends are held to it here, before an `Application` exists,
    // so no arm of the writer meets an address it cannot read.
    if subject.addressed() {
        for value in std::iter::once(&from).chain(targets.iter()) {
            if let Err(why) = headwater_ref::Address::parse(value) {
                return Err(vec![PayloadError::Address {
                    at: at.to_string(),
                    step: format!("{} {}", subject.name(), subject.at(&from)),
                    found: value.clone(),
                    why: why.to_string(),
                }]);
            }
        }
    }

    let apply = Application::over(targets, text_of(entry, "task")).map_err(|why| {
        vec![PayloadError::Application {
            at: at.to_string(),
            step: format!("{} {}", subject.name(), subject.at(&from)),
            why,
        }]
    })?;

    let because = text_of(entry, "because").ok_or_else(|| {
        malformed("a step states `because`, which is why the publisher moved it".to_string())
    })?;

    Ok(Step {
        subject,
        from,
        apply,
        because,
    })
}

/// The two taxonomies a payload is held against, and why they are two.
///
/// A package with bundles ships one taxonomy for each selection a consumer can
/// make, so "the taxonomy this publishes" names a set rather than a tree. The
/// two ends of that set are the two fields here, and the module comment above
/// argues which half reads which.
pub struct Scope<'a> {
    /// The package's own source, resolved alone. The least any consumer
    /// resolves, because a consumer may select no bundle. A value declared here
    /// is declared under every selection, so a step whose source stands here
    /// moved for nobody.
    pub base: &'a Mapping,
    /// The base with every bundle the package ships. The most any consumer
    /// resolves, so a value declared here is a value this artifact can hold for
    /// somebody.
    pub shipped: &'a Mapping,
}

/// What the publisher can check about its own payload, against the taxonomies it
/// is publishing and the version it is publishing it as.
///
/// The other half — whether the source ever existed — needs the taxonomy the
/// consumer holds, and the module comment says why that half is reported rather
/// than refused.
pub fn holds(payload: &Payload, scope: &Scope, version: &str) -> Vec<PayloadError> {
    let mut refusals = Vec::new();

    match release::satisfies(&payload.to, version) {
        Err(why) => refusals.push(PayloadError::Range {
            at: payload.at.clone(),
            range: payload.to.clone(),
            why,
        }),
        Ok(false) => refusals.push(PayloadError::NotThisVersion {
            at: payload.at.clone(),
            to: payload.to.clone(),
            version: version.to_string(),
        }),
        Ok(true) => {}
    }
    match release::satisfies(&payload.from, version) {
        Err(why) => refusals.push(PayloadError::Range {
            at: payload.at.clone(),
            range: payload.from.clone(),
            why,
        }),
        Ok(true) => refusals.push(PayloadError::FromItself {
            at: payload.at.clone(),
            from: payload.from.clone(),
            version: version.to_string(),
        }),
        Ok(false) => {}
    }

    for step in &payload.steps {
        // The narrowest selection for the source half and the widest for the
        // target half. One reader, two trees: `declares` is untouched and the
        // asymmetry is here, where the module comment argues it.
        if declares(scope.base, &step.subject, &step.from) {
            refusals.push(PayloadError::SourceStands {
                at: payload.at.clone(),
                step: step.at(),
                subject: step.subject.name(),
            });
        }
        for target in step.apply.targets() {
            if !declares(scope.shipped, &step.subject, target) {
                refusals.push(PayloadError::TargetAbsent {
                    at: payload.at.clone(),
                    step: step.at(),
                    target: target.clone(),
                    subject: step.subject.name(),
                });
            }
        }
    }
    refusals
}

/// The address one `overlay_address` step moves `address` to.
///
/// `None` where `from` is not a prefix of `address`, which is a caller holding
/// a site the step does not cover, and `None` where any of the three does not
/// parse. Both are refused before a writer runs, and answering rather than
/// panicking keeps a hand-built [`Step`] out of an abort.
///
/// The substitution is over segments and never over text. `kinds.play` is a
/// prefix of `kinds.playbook` as text and of neither address as an address, and
/// a rewrite that worked on text would re-address a declaration nobody named.
pub fn readdressed(address: &str, from: &str, to: &str) -> Option<String> {
    let address = headwater_ref::Address::parse(address).ok()?;
    let from = headwater_ref::Address::parse(from).ok()?;
    let to = headwater_ref::Address::parse(to).ok()?;
    if !from.is_prefix_of(&address) {
        return None;
    }
    let rest = &address.segments()[from.segments().len()..];
    Some(
        to.segments()
            .iter()
            .chain(rest)
            .cloned()
            .collect::<Vec<String>>()
            .join("."),
    )
}

/// Whether a resolved taxonomy declares one value of one subject.
///
/// Over a resolved taxonomy and never over a source, because
/// `values: $vocabularies.lifecycle_state` is a reference and a reader of the
/// source would answer that a facet declares no value at all.
pub fn declares(taxonomy: &Mapping, subject: &Subject, value: &str) -> bool {
    match subject {
        Subject::Kind => taxonomy
            .get("kinds")
            .and_then(|node| node.value.as_map())
            .map(|kinds| kinds.get(value).is_some())
            .unwrap_or(false),
        Subject::FacetValue { facet } => taxonomy
            .get("facets")
            .and_then(|node| node.value.as_map())
            .and_then(|facets| facets.get(facet))
            .and_then(|node| node.value.as_map())
            .and_then(|declaration| declaration.get("values"))
            .and_then(|node| node.value.as_seq())
            .map(|values| values.iter().any(|item| named(&item.value) == Some(value)))
            .unwrap_or(false),
        // An address, so the question is whether the tree holds a node there.
        // `crate::merge::lookup` is the reader the resolver walks addresses
        // with, and a second walk here could answer differently about a path
        // that runs through a sequence.
        Subject::OverlayAddress => headwater_ref::Address::parse(value)
            .ok()
            .and_then(|address| crate::merge::lookup(taxonomy, address.segments()))
            .is_some(),
    }
}

/// The value one entry of a `values` list carries, in either spelling: a bare
/// scalar, or a mapping that carries `value:` beside a role.
pub(crate) fn named(value: &headwater_yaml::Value) -> Option<&str> {
    match value {
        headwater_yaml::Value::Scalar(scalar) => Some(scalar.text.as_str()),
        headwater_yaml::Value::Map(map) => map
            .get("value")
            .and_then(|node| node.value.as_scalar())
            .map(|scalar| scalar.text.as_str()),
        headwater_yaml::Value::Seq(_) => None,
    }
}

/// Every refusal as the error type the rest of this crate reports.
pub fn as_errors(source: &str, refusals: &[PayloadError]) -> Vec<ResolveError> {
    refusals
        .iter()
        .map(|refusal| {
            ResolveError::new(
                ResolveErrorKind::SourceRefused(refusal.to_string()),
                source,
                "",
                headwater_yaml::Span::default(),
            )
        })
        .collect()
}

fn text_of(map: &Mapping, key: &str) -> Option<String> {
    map.get(key)
        .and_then(|node| node.value.as_scalar())
        .map(|scalar| scalar.text.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn payload(steps: &str) -> Result<Payload, Vec<PayloadError>> {
        payload_over(">=1 <2", ">=2 <3", steps)
    }

    /// The same payload over two ranges the case states, because the ranges a
    /// publisher writes are not always the disjoint pair `payload` hardcodes.
    fn payload_over(from: &str, to: &str, steps: &str) -> Result<Payload, Vec<PayloadError>> {
        read(
            &format!("migration:\n  from: \"{from}\"\n  to: \"{to}\"\nsteps:\n{steps}"),
            "migrations/1-to-2.yml",
        )
    }

    fn one(steps: &str) -> PayloadError {
        let errors = payload(steps).expect_err("it refuses");
        assert_eq!(errors.len(), 1, "{errors:?}");
        errors.into_iter().next().expect("one")
    }

    /// The distinction the whole format rests on at the parse boundary.
    ///
    /// `to: []` is a publisher who said that nothing replaces the value, and an
    /// absent `to` is a publisher who did not say. An `unwrap_or_default` would
    /// read the second as the first, and every step that forgot a target would
    /// silently become a re-statement task over the documents that carry it.
    #[test]
    fn an_absent_target_list_is_not_an_empty_one() {
        let absent =
            one("  - subject: facet_value\n    facet: status\n    from: draft\n    because: why\n");
        assert!(
            matches!(&absent, PayloadError::Malformed { what, .. } if what.contains("did not say")),
            "{absent}"
        );

        let empty = payload(
            "  - subject: facet_value\n    facet: status\n    from: draft\n    to: []\n    task: \
             re-state it\n    because: why\n",
        )
        .expect("an empty list is a legal re-statement");
        assert!(matches!(
            empty.steps[0].apply,
            Application::Restatement { .. }
        ));
    }

    /// The three applications, out of the target list alone.
    #[test]
    fn the_application_is_derived_from_the_target_list() {
        let mechanical = Application::over(vec!["one".into()], None).expect("one target");
        assert!(mechanical.mechanical());
        assert_eq!(mechanical.targets().len(), 1);
        assert_eq!(mechanical.task(), None);

        let choice = Application::over(vec!["one".into(), "two".into()], Some("pick".into()))
            .expect("two targets and a task");
        assert!(!choice.mechanical());
        assert_eq!(choice.task(), Some("pick"));

        let restated =
            Application::over(Vec::new(), Some("re-state".into())).expect("no target and a task");
        assert!(restated.targets().is_empty());
        assert!(!restated.mechanical());
    }

    /// A task beside one target has nowhere to go, and a reader that dropped it
    /// would be the defect this payload exists to stop.
    #[test]
    fn a_task_on_a_mechanical_step_is_refused_rather_than_dropped() {
        let refused = Application::over(vec!["one".into()], Some("a question".into()))
            .expect_err("it refuses");
        assert!(refused.contains("applies with no judgment"), "{refused}");
    }

    /// A choice and a re-statement both need somebody to act, and a step that
    /// names nobody is a question that no task list would carry.
    #[test]
    fn a_judgment_step_with_no_task_is_refused() {
        for targets in [Vec::new(), vec!["one".into(), "two".into()]] {
            let count = targets.len();
            assert!(
                Application::over(targets, None).is_err(),
                "{count} targets and no task"
            );
        }
    }

    /// The rewrite is over segments, and a text-level prefix replace is the
    /// defect this case names.
    ///
    /// `kinds.play` is a prefix of `kinds.playbook` as text and of neither
    /// address as an address. A `replacen` over the string would re-address a
    /// declaration that the step does not cover, and this repository's own
    /// overlay holds pairs of that shape.
    #[test]
    fn an_address_is_moved_by_segment_and_never_by_text() {
        assert_eq!(
            readdressed("kinds.play.purpose", "kinds.play", "kinds.script"),
            Some("kinds.script.purpose".to_string())
        );
        assert_eq!(
            readdressed("kinds.play", "kinds.play", "kinds.script"),
            Some("kinds.script".to_string()),
            "the address that is the path itself moves whole"
        );
        assert_eq!(
            readdressed("kinds.playbook.purpose", "kinds.play", "kinds.script"),
            None,
            "a text prefix that is not an address prefix moves nothing"
        );
        assert_eq!(
            readdressed("regimes.language.ste_house", "kinds.play", "kinds.script"),
            None
        );
    }

    /// A step over an address is a remedy for the one dimension whose subject
    /// is the schema.
    #[test]
    fn an_overlay_address_step_remedies_addressability() {
        assert_eq!(Subject::OverlayAddress.remedies(), ["addressability"]);
        assert!(Subject::OverlayAddress.addressed());
        assert!(!Subject::Kind.addressed());
        assert!(!Subject::FacetValue {
            facet: "status".into()
        }
        .addressed());
    }

    /// A `facet` key on a `kind` step is a key this engine would read and drop.
    #[test]
    fn a_key_a_subject_does_not_take_is_refused() {
        let refused = one(
            "  - subject: kind\n    facet: status\n    from: decision\n    to: \
                           [ruling]\n    because: why\n",
        );
        assert!(
            matches!(&refused, PayloadError::Malformed { what, .. } if what.contains("read and dropped")),
            "{refused}"
        );
    }

    /// A subject outside the closed set names the set it is outside of.
    #[test]
    fn a_subject_outside_the_set_names_the_set() {
        let refused = one(
            "  - subject: shelf\n    from: decisions\n    to: [rulings]\n    \
                           because: why\n",
        );
        assert!(
            matches!(&refused, PayloadError::Subject { found, .. } if found == "shelf"),
            "{refused}"
        );
        assert!(
            refused.to_string().contains("facet_value, kind"),
            "{refused}"
        );
    }

    /// A later format is refused rather than read as this one.
    #[test]
    fn a_later_format_is_refused() {
        let refused = read(
            "migration:\n  format: 2\n  from: \">=1 <2\"\n  to: \">=2 <3\"\nsteps: []\n",
            "migrations/1-to-2.yml",
        )
        .expect_err("it refuses");
        assert!(
            matches!(refused[0], PayloadError::Format { .. }),
            "{refused:?}"
        );
    }

    /// The subject fixes the dimension, and no payload can vary it.
    #[test]
    fn the_remedy_is_fixed_by_the_subject() {
        assert_eq!(
            Subject::FacetValue {
                facet: "status".into()
            }
            .remedies(),
            ["instance_validity", "consequence"]
        );
        assert_eq!(Subject::Kind.remedies(), ["classification"]);
    }

    fn taxonomy(text: &str) -> Mapping {
        headwater_yaml::load(text)
            .expect("it loads")
            .value
            .as_map()
            .expect("a mapping")
            .clone()
    }

    /// A `values` list is written in two spellings, and a reader of one alone
    /// would answer that the base package declares no lifecycle value at all.
    #[test]
    fn a_value_is_found_in_either_spelling() {
        let status = Subject::FacetValue {
            facet: "status".into(),
        };
        let mapped = taxonomy(
            "facets:\n  status:\n    values:\n      - {value: draft, role: initial}\n      - \
             {value: current}\n",
        );
        assert!(declares(&mapped, &status, "draft"));
        assert!(!declares(&mapped, &status, "retired"));

        let bare = taxonomy("facets:\n  status:\n    values: [draft, current]\n");
        assert!(declares(&bare, &status, "current"));
        assert!(!declares(&bare, &status, "retired"));

        let kinds = taxonomy("kinds:\n  decision: {}\n");
        assert!(declares(&kinds, &Subject::Kind, "decision"));
        assert!(!declares(&kinds, &Subject::Kind, "ruling"));
    }

    /// Both ends of a payload are ranges, read by the one piece of version
    /// arithmetic this engine has.
    #[test]
    fn a_payload_covers_a_move_between_two_versions() {
        let built = payload(
            "  - subject: facet_value\n    facet: status\n    from: draft\n    to: [outline]\n    \
             because: why\n",
        )
        .expect("it reads");
        assert!(built.covers("1.4.0", "2.0.0").expect("both read"));
        assert!(!built.covers("2.0.0", "3.0.0").expect("both read"));
        assert!(!built.covers("0.9.0", "2.0.0").expect("both read"));
    }

    /// Two ranges that overlap do not order the move between them.
    ///
    /// A publisher may write a `from` and a `to` that share versions, which
    /// nothing refuses and nothing should: the ranges say which versions the
    /// steps were written against, not which direction the move runs in. So
    /// the two range readings alone hold for a move from a version to itself
    /// and for a move down, and the predicate has to relate its two arguments
    /// rather than read each one against its own range.
    #[test]
    fn a_payload_covers_no_move_that_is_not_forward() {
        let built = payload_over(
            ">=1 <3",
            ">=2 <3",
            "  - subject: facet_value\n    facet: status\n    from: draft\n    to: [outline]\n    \
             because: why\n",
        )
        .expect("it reads");
        assert!(
            built.covers("1.4.0", "2.0.0").expect("both read"),
            "the move the payload is for"
        );
        assert!(
            !built.covers("2.5.0", "2.5.0").expect("both read"),
            "a version does not migrate to itself"
        );
        assert!(
            !built.covers("2.5.0", "2.1.0").expect("both read"),
            "a payload runs forward only"
        );
    }

    /// Two pre-releases of one release are two versions and one of them is
    /// later. An order over the three numbers alone reads them as equal, and
    /// the payload between them is then selected by nothing.
    #[test]
    fn a_payload_covers_a_move_between_two_pre_releases_of_one_release() {
        const STEP: &str = "  - subject: facet_value\n    facet: status\n    from: draft\n    \
                            to: [outline]\n    because: why\n";
        let (first, second) = ("5.10.1-acme.1", "5.10.1-acme.2");
        let built =
            payload_over("=5.10.1-acme.1", "=5.10.1-acme.2", STEP).expect("the payload reads");
        assert_eq!(built.covers(first, second), Ok(true));
        assert_eq!(built.passed_over(first, second), None);

        let wide = ">=5.10.1-acme.1 <5.11";
        let built = payload_over(wide, wide, STEP).expect("the payload reads");
        assert_eq!(built.covers(first, second), Ok(true));
        assert_eq!(built.covers("5.10.1-acme.9", "5.10.1-acme.10"), Ok(true));
        assert_eq!(built.covers(second, "5.10.1"), Ok(true));
        assert_eq!(built.covers(second, first), Ok(false));
        assert_eq!(built.covers(second, second), Ok(false));
        assert_eq!(built.covers("5.10.1+a", "5.10.1+b"), Ok(false));
        assert_eq!(built.passed_over(second, first), None);
    }

    /// A range that the numbers alone would hold names the version it passes
    /// over, at either end, and a payload for another upgrade says nothing.
    #[test]
    fn a_payload_that_passes_over_a_pre_release_says_which_end_did() {
        let built = payload_over(
            ">=4 <5",
            ">=5 <6",
            "  - subject: facet_value\n    facet: status\n    from: draft\n    to: [outline]\n    \
             because: why\n",
        )
        .expect("it reads");
        assert_eq!(built.covers("4.2.0", "5.10.1-acme.1"), Ok(false));
        let why = built
            .passed_over("4.2.0", "5.10.1-acme.1")
            .expect("the `to` range passes it over");
        assert!(
            why.contains("its `to` range does not take 5.10.1-acme.1"),
            "{why}"
        );
        assert!(!why.contains("`from` range"), "{why}");
        let why = built
            .passed_over("4.2.0-acme.1", "5.1.0-acme.1")
            .expect("both ranges pass one over");
        assert!(why.contains("its `from` range"), "{why}");
        assert!(why.contains("its `to` range"), "{why}");
        assert_eq!(built.passed_over("4.2.0", "5.0.0"), None);
        assert_eq!(built.passed_over("3.0.0", "5.10.1-acme.1"), None);
        assert_eq!(built.passed_over("4.2.0-acme.1", "6.0.0"), None);

        // Two ends that hold by the numbers and a move that runs down.
        let built = payload_over(
            ">=1 <9",
            ">=1 <9",
            "  - subject: facet_value\n    facet: status\n    from: draft\n    to: [outline]\n    \
             because: why\n",
        )
        .expect("it reads");
        assert_eq!(built.passed_over("5.1.0-a.2", "5.1.0-a.1"), None);
        assert!(built.passed_over("5.1.0-a.1", "5.1.0-a.2").is_some());
    }

    /// One scope over one tree, for the cases that are not about the two ends.
    fn alone(taxonomy: &Mapping) -> Scope<'_> {
        Scope {
            base: taxonomy,
            shipped: taxonomy,
        }
    }

    /// The publisher's half: a source that still stands, and a target that is
    /// not there.
    #[test]
    fn the_publisher_is_held_to_the_taxonomy_it_ships() {
        let built = payload(
            "  - subject: facet_value\n    facet: status\n    from: draft\n    to: [outline]\n    \
             because: why\n",
        )
        .expect("it reads");

        let moved = taxonomy("facets:\n  status:\n    values: [outline, current]\n");
        assert!(holds(&built, &alone(&moved), "2.0.0").is_empty());

        let unmoved = taxonomy("facets:\n  status:\n    values: [draft, outline]\n");
        assert!(matches!(
            holds(&built, &alone(&unmoved), "2.0.0")[..],
            [PayloadError::SourceStands { .. }]
        ));

        let dangling = taxonomy("facets:\n  status:\n    values: [current]\n");
        assert!(matches!(
            holds(&built, &alone(&dangling), "2.0.0")[..],
            [PayloadError::TargetAbsent { .. }]
        ));

        // A payload for another release, carried by this one.
        assert!(holds(&built, &alone(&moved), "3.0.0")
            .iter()
            .any(|error| matches!(error, PayloadError::NotThisVersion { .. })));
        assert!(holds(&built, &alone(&moved), "1.5.0")
            .iter()
            .any(|error| matches!(error, PayloadError::FromItself { .. })));
    }

    /// The two ends of the scope, and all four quadrants of the one step.
    ///
    /// The cheapest place a regression to one tree is caught: three of these
    /// four answers change if either half starts reading the other's tree.
    #[test]
    fn each_half_of_a_step_reads_its_own_end_of_the_scope() {
        let step = |from: &str, to: &str| {
            payload(&format!(
                "  - subject: facet_value\n    facet: status\n    from: {from}\n    to: \
                 [{to}]\n    because: why\n"
            ))
            .expect("it reads")
        };
        // The base declares `draft` and `current`; the widest selection adds
        // `outline`, which is what a bundle of this package would contribute.
        let base = taxonomy("facets:\n  status:\n    values: [draft, current]\n");
        let widest = taxonomy("facets:\n  status:\n    values: [draft, current, outline]\n");
        let scope = Scope {
            base: &base,
            shipped: &widest,
        };

        // A target only the widest selection declares is a value this artifact
        // can hold for somebody, so it is accepted.
        assert!(holds(&step("retired", "outline"), &scope, "2.0.0").is_empty());

        // A target neither end declares is a value no selection can hold.
        assert!(matches!(
            holds(&step("retired", "nowhere"), &scope, "2.0.0")[..],
            [PayloadError::TargetAbsent { .. }]
        ));

        // A source the base declares moved for nobody, and it is in both ends,
        // so this arm would also fire under a reading that used the widest.
        assert!(matches!(
            holds(&step("draft", "outline"), &scope, "2.0.0")[..],
            [PayloadError::SourceStands { .. }]
        ));

        // A source only the widest selection declares moved for the consumers
        // who selected that bundle and for no other, and this end says nothing.
        // This is the assertion that fails if the source half is widened.
        assert!(holds(&step("outline", "current"), &scope, "2.0.0").is_empty());
    }
}
