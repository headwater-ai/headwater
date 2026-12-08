// SPDX-License-Identifier: Apache-2.0
//! The two declarations the check layer reads: `obligations` and `controls`.
//!
//! The same posture as [`headwater_census::shelves`] and
//! [`headwater_graph::declarations`], for the same reason. Nothing here
//! validates a taxonomy. The meta-schema owns shape, `taxonomy validate` owns
//! referential integrity, and this module reads what a finding needs and
//! refuses only what it cannot use.
//!
//! # What a finding needs, and where the binding lives
//!
//! [The assurance model](../../../../docs/spec/assurance-model.md#findings): "Every
//! finding names the obligation that it serves." An obligation is data, and so
//! is the binding. A control names a mechanism and the obligations that
//! mechanism discharges, and the base package writes
//! `mechanism: check:relation.reciprocity.missing`. So the path from a rule to
//! its obligation runs through the control that names the rule, and this module
//! is that path.
//!
//! The engine reads two mechanism prefixes. `check:` names a rule id, and that
//! is the binding a finding travels along. `phase:` names a phase of the engine
//! itself, out of the closed set [`PHASES`] holds: a phase discharges an
//! obligation by doing the thing rather than by reporting a finding about it,
//! so it binds no finding and it still verifies its obligation. A mechanism
//! with any other prefix names something outside this engine — a schedule, a
//! hook, a pipeline. Such a control binds nothing here, and it is not an error:
//! [the assurance model](../../../../docs/spec/assurance-model.md) declares controls that no check layer runs.
//!
//! # The second prefix is what the two coverage obligations needed
//!
//! `OB-COV-1` and `OB-COV-3` of the base package carried no control, and the
//! file said so in a comment that read them as gaps. Neither is a gap. The
//! census classifies every file under the corpus root and writes an exception
//! line for each one it cannot, and every run prints what it saw, classified,
//! checked and skipped before it prints a finding. Both run on every
//! invocation. What was missing was a way to name a mechanism that discharges
//! an obligation without producing a finding, so the gap was in the mechanism
//! vocabulary rather than in the disposition vocabulary.
//!
//! # The projection, and the one rule it enforces about itself
//!
//! [The assurance model](../../../../docs/spec/assurance-model.md#every-obligation-has-exactly-one-disposition)
//! makes the register "generated, never authored": coverage by obligation, the
//! disposition of each, control health and the escaped findings are a
//! projection of the two declarations and of one run over them. [`Projection`]
//! is that view, and [`Projection::render`] is the artifact.
//!
//! [The assurance model](../../../../docs/spec/assurance-model.md) admits no silence: "an obligation with no disposition is itself a
//! finding". `verified` follows from a control, and the other two follow from a
//! member of the obligation. So an obligation that no control discharges and
//! that declares neither is the fourth state [the assurance model](../../../../docs/spec/assurance-model.md) forbids, and so is one that
//! declares a disposition *and* has a control. [`DISPOSITION`] reports both,
//! and [`MECHANISM`] reports [the assurance model](../../../../docs/spec/assurance-model.md)'s other sentence about the register: "a
//! control that names a mechanism that the engine does not implement, or a
//! pipeline that does not exist, is a finding".
//!
//! # A control the engine cannot run, or has not seen run, discharges nothing
//!
//! [The assurance model](../../../../docs/spec/assurance-model.md) reads `verified` as "one or more controls discharge it", and a
//! control whose mechanism this engine does not implement discharges nothing:
//! [`MECHANISM`]'s own message says so. An earlier edition still counted such
//! an obligation as verified, so a taxonomy could move its whole register to
//! `15 verified` with a mechanism name that reaches no code. That is the exact
//! claim the register exists to refuse, printed by the register.
//!
//! A control whose mechanism names something outside the engine is the same
//! claim in a different shape: nothing here runs the pipeline, so nothing
//! here has seen it run. An earlier edition counted such a control as
//! discharging on the strength of its declaration alone, and an obligation
//! whose only control named an external mechanism moved to `verified` with
//! nothing read to say the mechanism had ever executed, and named nowhere in
//! the report ([#934](https://github.com/headwater-ai/headwater/issues/934)).
//! [`crate::observation`] is the remedy: a committed snapshot naming the
//! control and the commit it ran against, read offline, the way
//! [`crate::claim::Claims`] already reads a store beside it. Presence in that
//! snapshot is what an external control now needs to discharge, and its
//! absence is [`Disposed::unobserved`].
//!
//! **Presence is the whole of what this checks.** The commit a snapshot names
//! is recorded and never compared: not against this repository's history, and
//! not against whether the taxonomy has moved since. A snapshot naming a
//! commit that never existed discharges exactly as well as one naming the
//! commit that actually ran, on the same terms
//! [`crate::observation`]'s module comment states in full, and
//! [HW-OBL-0199](../../../../docs/obligations/0199-an-observation-snapshot-records-a-commit-and-nothing-reads-it-back.md)
//! records the owner's ruling that keeps it so: the commit is provenance,
//! and the process of the adopter keeps it honest. [`OBSERVATION`] is the
//! narrower thing this module does check: whether the file itself could be read, whether each
//! entry in it names a control this taxonomy actually declares, and whether
//! any control is named more than once. A file or an entry that fails one of
//! those tests reads as absent rather than as verified, the same fail-safe
//! direction [`Disposed::unobserved`] already takes, and
//! [`Projection::findings`] says why rather than only showing a lower count.
//!
//! So [`Disposed::disposition`] reads what this run can run, and the obligation
//! falls to the disposition it states for itself. Where it states none, that is
//! [`Disposition::Undeclared`], and the engine invents neither of the other
//! two: [the assurance model](../../../../docs/spec/assurance-model.md)'s `gap` carries an owner and its `unverifiable` carries
//! reasoning, and neither is a value the engine is in a position to supply.
//! [`Disposed::contradicted`] keeps reading the declaration, and its comment
//! says why the two differ.
//!
//! Neither rule creates an instance, and [`crate::coverage`] is the precedent:
//! a rule whose subject is not a document accounts nothing against the census.
//! Their grain is [`Grain::Taxonomy`](crate::Grain::Taxonomy), which is a fifth
//! grain that [the check layer](../../../../docs/spec/check-layer.md)'s list does not hold.
//!
//! # Where this differs from [the check layer](../../../../docs/spec/check-layer.md), and it is worth stating
//!
//! [The check layer](../../../../docs/spec/check-layer.md#the-plugin-interface)
//! writes `obligation() -> ObligationId` as a method that a check implements.
//! That would be a second place where the binding lives, and [the assurance model](../../../../docs/spec/assurance-model.md) rules on
//! the general form of that mistake: "Two sources of truth for one binding is
//! exactly the drift that this system exists to kill." A check that named its
//! own obligation could name one that no register holds, and an adopter could
//! not rebind it without an edit to code they do not own. So the check declares
//! its id, the taxonomy binds the id to an obligation, and the runner stamps
//! the finding.
//! [Open obligations](../../../../docs/spec/open-obligations.md)
//! carries the disagreement.

use crate::finding::{Finding, Severity};
use crate::scope::Scope;
use crate::suppression::Inventory;
use headwater_census::shelves::DeclarationError;
use headwater_yaml::{Mapping, Span, Spanned, Value};

/// The prefix of a mechanism that names a rule of this engine.
const CHECK: &str = "check:";

/// The prefix of a mechanism that names a phase of this engine.
const PHASE: &str = "phase:";

/// The phases a control may name, which is the whole of what `phase:` reaches.
///
/// A phase discharges an obligation by running rather than by reporting. It is
/// a closed set for the reason `check:` is: a control that names a mechanism
/// this engine does not implement is a finding, and a set the engine cannot
/// enumerate cannot produce one.
pub const PHASES: [&str; 2] = ["census.classification", "runner.coverage_report"];

/// [The assurance model](../../../../docs/spec/assurance-model.md): an obligation carries exactly one disposition, and this reports the
/// two ways a taxonomy fails that.
pub const DISPOSITION: &str = "obligation.disposition.not_one";

/// [The assurance model](../../../../docs/spec/assurance-model.md): "A control that names a mechanism that the engine does not
/// implement, or a pipeline that does not exist, is a finding."
pub const MECHANISM: &str = "control.mechanism.unimplemented";

/// The committed observation snapshot ([`crate::observation`]) is unreadable,
/// malformed, names a control this taxonomy does not declare, or names one
/// control twice. A member of [`crate::RULES`], the same as [`DISPOSITION`]
/// and [`MECHANISM`]: `suppression::declared` reads that list as the closed
/// set an `headwater allow=` directive may name, and `adoption::read` reads it
/// the same way for a pending task, so a rule outside it can carry a finding
/// that nothing can suppress or hold pending. The base package binds it to
/// `OB-REG-3` through `CT-REG-3`, the way [`DISPOSITION`] and [`MECHANISM`]
/// reach `OB-REG-1` and `OB-REG-2` (HW-OBL-0170, #1492). Until 4.14.0 this
/// comment argued that no obligation should name it, because it reports on a
/// file under `.headwater/` rather than on a declaration inside the taxonomy.
/// 4.14.0 binds the pin rules, which read `.headwater/` too, so that argument
/// no longer separated this rule from its neighbors, and the register reads
/// the snapshot when it states what a control observed. It carries [`SCOPE`],
/// [`VERSION`] and [`EXPORTABLE_AS`] the same
/// way its two siblings do, so a reader of `served` sees three consistent
/// entries rather than one shaped differently.
pub const OBSERVATION: &str = "control.observation.invalid";

/// The grain of [`DISPOSITION`], [`MECHANISM`] and [`OBSERVATION`]. See the
/// module comment: none reads a document, so none creates an instance and
/// none accounts against the census.
pub const SCOPE: Scope = Scope::taxonomy();

/// Which edition of [`DISPOSITION`], [`MECHANISM`] and [`OBSERVATION`] reached
/// a verdict. Stated here for the reason [`crate::coverage::VERSION`] is: no
/// trait carries it.
///
/// Raise the rule version when a rule's behavior changes.
pub const VERSION: u32 = 1;

/// The emitter targets [`DISPOSITION`], [`MECHANISM`] and [`OBSERVATION`]
/// export to, stated here for the reason [`SCOPE`] is. Empty, and not because
/// nothing could say it: these rules are about the taxonomy rather than about
/// a document, and a front-matter schema has no instance to hold them
/// against.
pub const EXPORTABLE_AS: crate::scope::ExportTargets = &[];

/// The obligations and controls of a resolved taxonomy.
#[derive(Clone, Debug, Default)]
pub struct Register {
    /// In declaration order, because a report is read by a person.
    pub obligations: Vec<Obligation>,
    pub controls: Vec<Control>,
    /// Where the controls came from, where the caller read it, and `None`
    /// where it did not. [`Register::read`] leaves it `None`, because the
    /// resolved taxonomy records no origin for a declaration (#2228).
    pub provenance: Option<Provenance>,
}

/// Where the controls of a register came from, as the caller read it off the
/// tree: the vendored package the consumer takes, and the controls whose
/// mechanism the consumer's overlay writes (#2228).
///
/// [`MECHANISM`] reads it to tell two remedies apart. An adopter cannot edit a
/// control the package declares, so a finding on one names the package, this
/// engine's version and the package's `requires_engine`, and says a later
/// engine may carry the mechanism. A control whose mechanism the overlay
/// writes is the adopter's to edit, and its finding keeps the text it had.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Provenance {
    /// This engine's version. The caller passes it in, and nothing in this
    /// crate reads `headwater_resolve::release::ENGINE` for it, so a recorded
    /// fixture can hold a fixed string across a release.
    pub engine: String,
    /// The vendored package by the name the consumer takes it under.
    pub package: String,
    /// The version the package's manifest states, where it states one.
    pub version: Option<String>,
    /// The package's `requires_engine` as written, or `None` where it states
    /// none.
    pub requires_engine: Option<String>,
    /// Each control whose `mechanism` the overlay writes, by an `add` or an
    /// `override`. The overlay wins over the package, so a package control
    /// whose mechanism the overlay overrides is the overlay's.
    pub overlay: std::collections::BTreeSet<String>,
    /// The package manifest under its path from the root, with the digest of
    /// its bytes, so a gate over a later tree sees a `requires_engine` edit.
    pub manifest: Option<(String, Option<String>)>,
}

impl Provenance {
    /// The reading over a repository, or `None` where no vendored package by
    /// the consumer's name is installed: then nothing says a control came from
    /// a package, and every finding keeps the overlay's text.
    pub fn read(
        root: &std::path::Path,
        consumer: &headwater_resolve::package::Consumer,
        engine: &str,
    ) -> Option<Self> {
        let (directory, manifest) = headwater_resolve::package::located(root, &consumer.package)?;
        let text = |key: &str| {
            manifest
                .get(key)
                .and_then(|node| node.value.as_scalar())
                .map(|scalar| scalar.text.clone())
        };
        let overlay = consumer
            .overlay
            .as_ref()
            .and_then(|path| std::fs::read_to_string(root.join(path)).ok())
            .and_then(|source| headwater_yaml::load(&source).ok())
            .and_then(|loaded| loaded.value.as_map().map(Self::overlay_mechanisms))
            .unwrap_or_default();
        let path = directory.join(headwater_resolve::package::MANIFEST);
        let manifest_input = path.strip_prefix(root).ok().map(|relative| {
            let relative = relative
                .components()
                .map(|part| part.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/");
            let digest = std::fs::read(&path)
                .ok()
                .map(|bytes| headwater_hash::digest(&bytes));
            (relative, digest)
        });
        Some(Provenance {
            engine: engine.to_string(),
            package: consumer.package.clone(),
            version: text("version"),
            requires_engine: text("requires_engine"),
            overlay,
            manifest: manifest_input,
        })
    }

    /// Each control whose `mechanism` an overlay writes. An overlay addresses
    /// a path with dots, so `controls.CT-1.mechanism`, `controls.CT-1` with a
    /// `mechanism` under it, and `controls` with `CT-1.mechanism` under it all
    /// write one leaf, and each names `CT-1`.
    pub fn overlay_mechanisms(overlay: &Mapping) -> std::collections::BTreeSet<String> {
        fn walk(
            path: &mut Vec<String>,
            value: &Value,
            out: &mut std::collections::BTreeSet<String>,
        ) {
            if path.first().map(String::as_str) != Some("controls") {
                return;
            }
            if path.len() >= 3 {
                if path[2] == "mechanism" {
                    out.insert(path[1].clone());
                }
                return;
            }
            if let Some(map) = value.as_map() {
                for entry in map {
                    let depth = path.len();
                    path.extend(entry.key.value.split('.').map(str::to_string));
                    walk(path, &entry.value.value, out);
                    path.truncate(depth);
                }
            }
        }
        let mut out = std::collections::BTreeSet::new();
        for operation in ["add", "override"] {
            let Some(map) = overlay.get(operation).and_then(|node| node.value.as_map()) else {
                continue;
            };
            for entry in map {
                let mut path: Vec<String> =
                    entry.key.value.split('.').map(str::to_string).collect();
                walk(&mut path, &entry.value.value, &mut out);
            }
        }
        out
    }

    /// The manifest this reading read, as a read-set input.
    pub fn inputs(&self) -> Vec<crate::instance::Input> {
        self.manifest
            .iter()
            .map(|(path, digest)| crate::instance::Input::new(path.clone(), digest.as_deref()))
            .collect()
    }

    /// The message tail and the remediation of a finding on a control the
    /// package declares, or `None` where the overlay writes the control's
    /// mechanism.
    fn package_text(&self, control: &str, mechanism: &str) -> Option<(String, String)> {
        if self.overlay.contains(control) {
            return None;
        }
        let package = match &self.version {
            Some(version) => format!("{} {version}", self.package),
            None => self.package.clone(),
        };
        let range = match &self.requires_engine {
            Some(range) => format!("requires an engine in `{range}`"),
            None => "states no `requires_engine`".to_string(),
        };
        Some((
            format!(
                ". The package {package} declares the control and {range}, and this engine is {}",
                self.engine
            ),
            format!(
                "a later engine than {} may implement {mechanism}, so take a later engine before \
                 you edit anything. Where no engine implements it, the control is the package's \
                 to change, so raise it with the publisher of {}",
                self.engine, self.package
            ),
        ))
    }
}

/// An obligation, read down to what a report needs.
///
/// The severity here is the obligation's, and it is not the severity a finding
/// carries. [The check layer](../../../../docs/spec/check-layer.md) rules that severity is the check's, and [the assurance model](../../../../docs/spec/assurance-model.md)'s own
/// example carries `error` on a finding against an obligation that carries
/// `medium`. The two scales measure different things: how much the invariant
/// matters, and how loudly one breach of it is reported.
#[derive(Clone, Debug)]
pub struct Obligation {
    pub id: String,
    pub statement: String,
    pub severity: Option<String>,
    /// The disposition this obligation states for itself, and `None` where it
    /// states none. `verified` is not a value here and never will be: it
    /// follows from a control, and a second place to write it is the drift
    /// [the assurance model](../../../../docs/spec/assurance-model.md) exists to kill.
    pub disposition: Option<Stated>,
    pub span: Span,
}

/// A disposition an obligation states, which is one of the two that no control
/// can supply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stated {
    /// [The assurance model](../../../../docs/spec/assurance-model.md): "No control yet. Wanted, and tracked with an owner and, ideally,
    /// a target."
    Gap {
        owner: String,
        target: Option<String>,
    },
    /// [The assurance model](../../../../docs/spec/assurance-model.md): "No mechanism can exist. Accepted, with the reasoning recorded."
    Unverifiable { reasoning: String },
}

/// A control, read down to the binding and to what a report needs of it.
#[derive(Clone, Debug)]
pub struct Control {
    pub id: String,
    pub mechanism: String,
    pub discharges: Vec<String>,
    /// Whether a finding of this control blocks a gate, which is [the check layer](../../../../docs/spec/check-layer.md)'s
    /// sense of the word. [The assurance model](../../../../docs/spec/assurance-model.md) wrote one member holding this and the class
    /// below, and control health cannot be read off a member holding two
    /// vocabularies. `None` where the control declares none, which blocks
    /// nothing.
    pub posture: Option<Posture>,
    /// When this control acts: one of [the assurance model](../../../../docs/spec/assurance-model.md)'s four control classes.
    pub acts: Option<String>,
    /// What [the assurance model](../../../../docs/spec/assurance-model.md) asks to be "recorded with the control", and `None` where a
    /// control records nothing.
    pub promotion: Option<Promotion>,
    /// The classes of finding this control does not block, and empty where it
    /// spares none. [The check layer](../../../../docs/spec/check-layer.md) gives the gate to the control, so an
    /// exemption from the gate is the control's too (#2100, #2103).
    pub spares: Vec<Spare>,
    pub span: Span,
}

/// A class of finding that a blocking control can leave out of its gate: a
/// closed set of three, `white_space` (#2100), `existing` (#2103) and
/// `leading_white_space` (#2278).
///
/// A value outside the set is refused rather than ignored, for the reason a
/// posture outside its set is: a typo would otherwise leave the gate as it was
/// and say nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Spare {
    /// Every file the change touched differs from its prior version only in
    /// line endings, trailing white space and blank lines. See
    /// [`crate::change::normalized`]. Indentation is content to this class.
    WhiteSpace,
    /// Every file the change touched differs from its prior version only in
    /// white space and in the indentation of its lines, and stands at a path
    /// one of these patterns matches. See [`crate::change::dedented`]. It is
    /// declared with its patterns and never bare, because indentation is
    /// syntax in some languages, so the adopter names the files where it is
    /// not (#2278, option a). The list is never empty.
    LeadingWhiteSpace(Vec<headwater_meta::Pattern>),
    /// The finding stood before the change: the change does not carry its
    /// document, or the prior version of the document held as many findings
    /// with the same rule and message. Admitted only on a rule that reads one
    /// document at a time. See [`crate::existing`].
    Existing,
}

impl Spare {
    /// The value as the taxonomy writes it.
    pub fn name(&self) -> &'static str {
        match self {
            Spare::WhiteSpace => "white_space",
            Spare::Existing => "existing",
            Spare::LeadingWhiteSpace(_) => "leading_white_space",
        }
    }

    /// Whether this spare leaves a file of class `class` at `path` out of a
    /// gate on a suspect finding: `white_space` spares a white-space file
    /// anywhere, and `leading_white_space` spares a white-space or a
    /// leading-white-space file at a path one of its patterns matches.
    pub fn spares_file(&self, class: crate::spare::Class, path: &str) -> bool {
        use crate::spare::Class;
        match self {
            Spare::WhiteSpace => class == Class::WhiteSpace,
            Spare::LeadingWhiteSpace(patterns) => {
                matches!(class, Class::WhiteSpace | Class::LeadingWhiteSpace)
                    && patterns.iter().any(|pattern| pattern.matches(path))
            }
            Spare::Existing => false,
        }
    }
}

/// The classes a control can spare, as a refusal names them.
const SPARE_CLASSES: &str =
    "`white_space`, `existing` or `{leading_white_space: [<file pattern>, ...]}`";

/// One item of a control's `spares`: a bare class, or the one-key mapping
/// `{leading_white_space: [<pattern>, ...]}` with at least one pattern.
fn read_spare(id: &str, item: &Spanned<Value>, span: Span) -> Result<Spare, DeclarationError> {
    let refused = |what: String| DeclarationError {
        message: format!("control `{id}` spares {what}, and a control can spare {SPARE_CLASSES}"),
        span,
    };
    if let Some(map) = item.value.as_map() {
        let [entry] = map.entries() else {
            return Err(refused(format!("a mapping of {} keys", map.len())));
        };
        let key = entry.key.value.as_str();
        if key != "leading_white_space" {
            return Err(refused(format!("`{{{key}: ...}}`")));
        }
        let patterns: Vec<String> = entry
            .value
            .value
            .as_seq()
            .into_iter()
            .flatten()
            .filter_map(|pattern| pattern.value.as_scalar().map(|scalar| scalar.text.clone()))
            .collect();
        if patterns.is_empty() {
            return Err(DeclarationError {
                message: format!(
                    "control `{id}` spares `leading_white_space` with no file pattern. It \
                     spares a re-indent only at the files its patterns name, so name at least \
                     one: `{{leading_white_space: [\"**/*.java\"]}}`"
                ),
                span,
            });
        }
        return Ok(Spare::LeadingWhiteSpace(
            patterns
                .iter()
                .map(|pattern| headwater_meta::Pattern::new(pattern))
                .collect(),
        ));
    }
    let text = item
        .value
        .as_scalar()
        .map(|scalar| scalar.text.clone())
        .unwrap_or_default();
    match text.as_str() {
        "white_space" => Ok(Spare::WhiteSpace),
        "existing" => Ok(Spare::Existing),
        "leading_white_space" => Err(DeclarationError {
            message: format!(
                "control `{id}` spares `leading_white_space` with no file pattern. Indentation \
                 is syntax in some languages, so the class is declared with the files it \
                 covers: `{{leading_white_space: [\"**/*.java\"]}}`"
            ),
            span,
        }),
        _ => Err(refused(format!("`{text}`"))),
    }
}

/// Whether a finding of a control blocks a gate: [the check layer](../../../../docs/spec/check-layer.md)'s sense of the word,
/// and a closed set of two ([the register of open obligations](../../../../docs/spec/open-obligations.md)).
///
/// The adopter sets it, with an overlay `override` (owner ruling on #2015,
/// 2026-11-22), and [`crate::Run::fails_strict`] is what reads it. A value
/// outside the set is refused rather than read as advisory, because a typo in
/// a promotion would otherwise leave the gate open and say nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Posture {
    /// A finding is reported, and it stops a strict run only at `error`.
    Advisory,
    /// A live finding stops a strict run, whatever its severity.
    Blocking,
}

impl Posture {
    /// The value as the taxonomy writes it.
    pub fn name(self) -> &'static str {
        match self {
            Posture::Advisory => "advisory",
            Posture::Blocking => "blocking",
        }
    }

    fn read(text: &str) -> Option<Posture> {
        match text {
            "advisory" => Some(Posture::Advisory),
            "blocking" => Some(Posture::Blocking),
            _ => None,
        }
    }
}

/// The promotion record: one key per subsection of [the assurance model](../../../../docs/spec/assurance-model.md)'s promotion section.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Promotion {
    /// The control is on the promotion path, and these are the criteria that
    /// would finish it.
    Criteria {
        window: String,
        threshold: String,
        sample: String,
    },
    /// "Where promotion does not apply": one error class is unrecoverable, so
    /// the control ships at its final posture.
    FinalPosture { reasoning: String },
    /// "Where promotion cannot finish": the remediation needs judgment,
    /// whatever the measured false-positive rate.
    PermanentlyAdvisory { reasoning: String },
    /// "Promotion measures a rule, and not a producer of facts": there is no
    /// false-positive rate to measure, and the instrument is a fixture set.
    ProducesFacts { reasoning: String },
}

impl Promotion {
    /// The phrase a report prints, in the order a summary counts them.
    pub fn name(&self) -> &'static str {
        match self {
            Promotion::Criteria { .. } => "with criteria",
            Promotion::FinalPosture { .. } => "at a final posture",
            Promotion::PermanentlyAdvisory { .. } => "permanently advisory",
            Promotion::ProducesFacts { .. } => "producing facts rather than findings",
        }
    }
}

/// What a control's mechanism names, as far as this engine can tell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mechanism {
    /// A rule this run carries.
    Rule(String),
    /// A phase of this engine, from [`PHASES`].
    Phase(String),
    /// A `check:` or `phase:` name this engine does not implement. [The assurance model](../../../../docs/spec/assurance-model.md) calls
    /// this a finding, and [`MECHANISM`] is that finding.
    Unimplemented(String),
    /// A prefix this engine does not read. Not an error: [the assurance model](../../../../docs/spec/assurance-model.md) declares
    /// controls that no check layer runs, and the register says only that this
    /// run did not observe it.
    External(String),
}

/// What a rule reaches through the controls that name it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Bound {
    /// One obligation, which is the one a finding names.
    To(String),
    /// No control names this rule, so a finding from it names no obligation.
    /// [The assurance model](../../../../docs/spec/assurance-model.md) calls such a rule one that did not earn its place, and the run
    /// says so rather than inventing an identifier no register would recognize.
    Unnamed,
    /// The controls that name this rule reach more than one obligation. [The assurance model](../../../../docs/spec/assurance-model.md)
    /// gives a finding one field, so the engine binds none and names them all.
    Several(Vec<String>),
}

impl Register {
    /// Read `obligations` and `controls` from the root of a resolved taxonomy.
    ///
    /// Both are optional at this layer. A taxonomy that declares neither is a
    /// corpus whose findings name no obligation, which is a true report of a
    /// package that has not declared any.
    pub fn read(root: &Mapping) -> Result<Self, Vec<DeclarationError>> {
        let mut errors = Vec::new();
        let mut register = Register::default();

        if let Some(obligations) = root.get("obligations") {
            match &obligations.value {
                Value::Map(map) => {
                    for entry in map {
                        match read_obligation(&entry.key.value, &entry.value.value, entry.key.span)
                        {
                            Ok(obligation) => register.obligations.push(obligation),
                            Err(error) => errors.push(error),
                        }
                    }
                }
                other => errors.push(DeclarationError {
                    message: format!(
                        "`obligations` is {}, and it names obligations",
                        other.kind_name()
                    ),
                    span: obligations.span,
                }),
            }
        }

        if let Some(controls) = root.get("controls") {
            match &controls.value {
                Value::Map(map) => {
                    for entry in map {
                        match read_control(&entry.key.value, &entry.value.value, entry.key.span) {
                            Ok(control) => register.controls.push(control),
                            Err(error) => errors.push(error),
                        }
                    }
                }
                other => errors.push(DeclarationError {
                    message: format!("`controls` is {}, and it names controls", other.kind_name()),
                    span: controls.span,
                }),
            }
        }

        if errors.is_empty() {
            Ok(register)
        } else {
            Err(errors)
        }
    }

    /// Whether any control of this register names `rule` as its mechanism,
    /// whatever it discharges. An entry of [`crate::OPT_IN`] runs only where
    /// this holds.
    pub fn names(&self, rule: &str) -> bool {
        self.controls
            .iter()
            .any(|control| control.mechanism.strip_prefix(CHECK) == Some(rule))
    }

    /// The obligation a rule serves, through the controls that name it.
    pub fn bound(&self, rule: &str) -> Bound {
        let mut named: Vec<String> = Vec::new();
        for control in &self.controls {
            let Some(mechanism) = control.mechanism.strip_prefix(CHECK) else {
                continue;
            };
            if mechanism != rule {
                continue;
            }
            for obligation in &control.discharges {
                if !named.contains(obligation) {
                    named.push(obligation.clone());
                }
            }
        }
        match named.len() {
            0 => Bound::Unnamed,
            1 => Bound::To(named.remove(0)),
            _ => Bound::Several(named),
        }
    }

    pub fn obligation(&self, id: &str) -> Option<&Obligation> {
        self.obligations.iter().find(|entry| entry.id == id)
    }

    /// What a control's mechanism names, as far as this engine can tell.
    pub fn mechanism(&self, control: &Control) -> Mechanism {
        if let Some(rule) = control.mechanism.strip_prefix(CHECK) {
            return match crate::RULES.contains(&rule) {
                true => Mechanism::Rule(rule.to_string()),
                false => Mechanism::Unimplemented(control.mechanism.clone()),
            };
        }
        if let Some(phase) = control.mechanism.strip_prefix(PHASE) {
            return match PHASES.contains(&phase) {
                true => Mechanism::Phase(phase.to_string()),
                false => Mechanism::Unimplemented(control.mechanism.clone()),
            };
        }
        Mechanism::External(control.mechanism.clone())
    }
}

/// The disposition of one obligation, which is derived and never declared
/// whole. See [`Disposed`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Disposition {
    /// One or more controls discharge it, and this engine can run at least one
    /// of them, or has read a committed observation that one of them ran. A
    /// control that names a mechanism the engine does not implement discharges
    /// nothing, and neither does one that names a mechanism outside the engine
    /// with no observation naming it: both are a control only on paper. See
    /// [`Disposed::unimplemented`] and [`Disposed::unobserved`].
    Verified,
    /// Nothing discharges it, and the obligation states a gap.
    Gap,
    /// Nothing discharges it, and the obligation is accepted as unverifiable.
    Unverifiable,
    /// Nothing discharges it and it states nothing. The state [the assurance model](../../../../docs/spec/assurance-model.md) forbids.
    Undeclared,
}

impl Disposition {
    pub fn name(self) -> &'static str {
        match self {
            Disposition::Verified => "verified",
            Disposition::Gap => "gap",
            Disposition::Unverifiable => "unverifiable",
            Disposition::Undeclared => "with no disposition",
        }
    }
}

/// One obligation and what became of it.
///
/// The disposition is not a field, because storing it beside the two things it
/// is derived from is the second source of truth all over again. It is a
/// function of the controls that discharge this obligation and of what the
/// obligation states for itself, and both are here.
#[derive(Clone, Debug)]
pub struct Disposed {
    pub id: String,
    pub severity: Option<String>,
    /// The controls that name it under `discharges`, in declaration order.
    /// Naming it is not discharging it: see [`Disposed::unimplemented`].
    pub controls: Vec<String>,
    /// The subset of [`Disposed::controls`] whose mechanism is
    /// [`Mechanism::Unimplemented`], in the same order.
    ///
    /// Such a control discharges nothing in this run, and the disposition is
    /// derived from the difference. An engine that later implements the
    /// mechanism moves the obligation to `verified` with no edit to any
    /// declaration, which is the property that makes this a run-time fact
    /// rather than a declaration defect.
    pub unimplemented: Vec<String>,
    /// The subset of [`Disposed::controls`] whose mechanism is
    /// [`Mechanism::External`] and that no committed observation names, in the
    /// same order.
    ///
    /// The same run-time-fact property as [`Disposed::unimplemented`], and the
    /// other half of the same defect: an earlier edition counted such a
    /// control as discharging on the strength of its declaration alone, with
    /// nothing the engine had read to say the mechanism had ever run. A
    /// snapshot naming it moves the obligation to `verified` with no edit to
    /// any declaration, the same way an implemented rule does. See
    /// [`crate::observation`].
    pub unobserved: Vec<String>,
    pub stated: Option<Stated>,
    /// Findings against this obligation that an author suppressed. A
    /// suppression does not undo a control, so it does not move the
    /// disposition. It is here because a reader of a verified obligation is
    /// owed the count of what escaped under it.
    pub escaped: usize,
    /// Findings against this obligation that the adoption payload holds.
    ///
    /// A separate counter from [`Disposed::escaped`] rather than a shared one.
    /// [The assurance model](../../../../docs/spec/assurance-model.md) fixes the precedence over three inventories so that they
    /// partition the escaped findings and no finding is counted twice, and one
    /// counter serving two buckets is that double count with the evidence
    /// thrown away. It does not move the disposition either: declared debt is
    /// not a missing control.
    pub pending: usize,
}

impl Disposed {
    /// Whether a control this engine can run, or has read an observation for,
    /// discharges it.
    ///
    /// The count rather than the list, because [`Disposed::unimplemented`] and
    /// [`Disposed::unobserved`] are each a subset of [`Disposed::controls`] by
    /// construction, and the two are disjoint: a control's mechanism is
    /// exactly one of [`Mechanism::Unimplemented`] and [`Mechanism::External`].
    pub fn discharged(&self) -> bool {
        self.controls.len() > self.unimplemented.len() + self.unobserved.len()
    }

    /// Why the controls that name this obligation do not discharge it, as one
    /// clause naming every one of them and the reason it does not run. Shared
    /// between [`Projection::findings`] and [`Projection::render`] so the two
    /// surfaces read the two exempt classes the same way.
    fn unresolved_reason(&self) -> String {
        let mut parts = Vec::new();
        if !self.unimplemented.is_empty() {
            parts.push(format!(
                "{} {} a mechanism this engine does not implement",
                self.unimplemented.join(", "),
                verb(self.unimplemented.len(), "names", "name")
            ));
        }
        if !self.unobserved.is_empty() {
            parts.push(format!(
                "{} {} a mechanism outside this engine that no committed observation names",
                self.unobserved.join(", "),
                verb(self.unobserved.len(), "names", "name")
            ));
        }
        parts.join(", and ")
    }

    /// The same two exempt classes as [`Disposed::unresolved_reason`], in the
    /// grammar [`Projection::render`] reports a claim in. A second method
    /// rather than a shared one because the two callers differ in verb
    /// ("names"/"claims") and in what follows the clause, and reproducing that
    /// difference by string surgery on one shared sentence would be harder to
    /// read than writing it twice.
    fn claim_reason(&self) -> String {
        let mut parts = Vec::new();
        if !self.unimplemented.is_empty() {
            parts.push(format!(
                "{} {} to discharge it under a mechanism this engine does not implement",
                self.unimplemented.join(", "),
                verb(self.unimplemented.len(), "claims", "claim")
            ));
        }
        if !self.unobserved.is_empty() {
            parts.push(format!(
                "{} {} to discharge it under a mechanism outside this engine that no committed \
                 observation names",
                self.unobserved.join(", "),
                verb(self.unobserved.len(), "claims", "claim")
            ));
        }
        parts.join(", and ")
    }

    pub fn disposition(&self) -> Disposition {
        match (self.discharged(), &self.stated) {
            (true, _) => Disposition::Verified,
            (false, Some(Stated::Gap { .. })) => Disposition::Gap,
            (false, Some(Stated::Unverifiable { .. })) => Disposition::Unverifiable,
            (false, None) => Disposition::Undeclared,
        }
    }

    /// Whether this obligation carries two dispositions rather than one: a
    /// control claims to discharge it and it also states a gap or an
    /// acceptance. [The assurance model](../../../../docs/spec/assurance-model.md) gives it exactly one, so this is the second thing
    /// [`DISPOSITION`] reports.
    ///
    /// This reads the declaration and not the run, which is the opposite of
    /// [`Disposed::disposition`] above and is deliberate. The defect is that
    /// the taxonomy wrote the binding in two places, and that is true of the
    /// text whether or not this engine implements the mechanism. To read the
    /// run here would hide one declaration defect behind another, and a
    /// corrected mechanism name would then raise a contradiction that was
    /// there all along.
    pub fn contradicted(&self) -> bool {
        !self.controls.is_empty() && self.stated.is_some()
    }

    /// Whether every control that names it is one this engine cannot run, so
    /// nothing discharges it and the controls are the reason.
    fn claimed_only(&self) -> bool {
        !self.controls.is_empty() && !self.discharged()
    }
}

/// One control and what this run can say about it.
#[derive(Clone, Debug)]
pub struct Health {
    pub id: String,
    pub mechanism: Mechanism,
    pub posture: Option<Posture>,
    pub acts: Option<String>,
    pub discharges: Vec<String>,
    pub promotion: Option<Promotion>,
    /// As [`Control::spares`]. [`crate::Run::blocked_by`] reads it.
    pub spares: Vec<Spare>,
}

/// The register as [the assurance model](../../../../docs/spec/assurance-model.md) asks for it: coverage by obligation, the disposition
/// of each, control health, and the findings that escaped under each.
#[derive(Clone, Debug, Default)]
pub struct Projection {
    /// In declaration order, because a report is read by a person.
    pub obligations: Vec<Disposed>,
    pub controls: Vec<Health>,
    /// Rules that reach no obligation, or more than one. [The assurance model](../../../../docs/spec/assurance-model.md): "a check that
    /// cannot say which invariant it protects did not earn its place."
    pub unbound: Vec<(&'static str, Bound)>,
    /// [`crate::observation::Observations::problems`], carried through so
    /// [`Projection::findings`] can report each one under [`OBSERVATION`]
    /// instead of the run reading a lower count with nothing to say why.
    observation_problems: Vec<crate::observation::Problem>,
    /// The `control` of every entry the observation snapshot names that no
    /// control in this register declares. A taxonomy edit that drops or
    /// renames a control leaves its old snapshot entry pointing at nothing,
    /// silently, unless this is read out.
    observation_undeclared: Vec<String>,
    /// The `control` of every entry that names a control more than one
    /// [`crate::observation::Observation`] of the snapshot already names.
    ///
    /// Read off [`crate::observation::Observations::entries`] directly rather
    /// than left to that module, because a literal duplicate key in the file
    /// is already a [`crate::observation::Problem::File`] on the YAML loader's
    /// own refusal, and the shape that still reaches here — two
    /// [`crate::observation::Observation`]s of one
    /// [`crate::observation::Observations`] sharing a control — is possible
    /// through [`crate::observation::Observations::of`] as much as through a
    /// file, so the check has to sit where both origins are one type.
    observation_duplicate: Vec<String>,
    /// [`Register::provenance`], carried through so [`Projection::findings`]
    /// can tell a package control from an overlay one under [`MECHANISM`].
    provenance: Option<Provenance>,
}

impl Projection {
    /// The projection of one register over the rules this engine carries, and
    /// over the observation snapshot the corpus has committed.
    ///
    /// It takes no run, because none of this is about a run: the same two
    /// declarations and the same snapshot produce the same register whatever
    /// the corpus holds beyond them. What a run adds is the escaped count, and
    /// [`Projection::escaped_from`] adds it afterwards for a reason its
    /// comment gives.
    pub fn of(register: &Register, observations: &crate::observation::Observations) -> Self {
        let obligations = register
            .obligations
            .iter()
            .map(|obligation| {
                let naming: Vec<&Control> = register
                    .controls
                    .iter()
                    .filter(|control| control.discharges.contains(&obligation.id))
                    .collect();
                Disposed {
                    id: obligation.id.clone(),
                    severity: obligation.severity.clone(),
                    controls: naming.iter().map(|control| control.id.clone()).collect(),
                    unimplemented: naming
                        .iter()
                        .filter(|control| {
                            matches!(register.mechanism(control), Mechanism::Unimplemented(_))
                        })
                        .map(|control| control.id.clone())
                        .collect(),
                    unobserved: naming
                        .iter()
                        .filter(|control| {
                            matches!(register.mechanism(control), Mechanism::External(_))
                                && !observations.observed(&control.id)
                        })
                        .map(|control| control.id.clone())
                        .collect(),
                    stated: obligation.disposition.clone(),
                    escaped: 0,
                    pending: 0,
                }
            })
            .collect();
        let controls = register
            .controls
            .iter()
            .map(|control| Health {
                id: control.id.clone(),
                mechanism: register.mechanism(control),
                posture: control.posture,
                acts: control.acts.clone(),
                discharges: control.discharges.clone(),
                promotion: control.promotion.clone(),
                spares: control.spares.clone(),
            })
            .collect();
        // An opt-in rule that no control names makes no instance, so it is not
        // a rule that reaches no obligation. See [`crate::OPT_IN`].
        let unbound = crate::RULES
            .iter()
            .filter(|rule| !crate::OPT_IN.contains(rule) || register.names(rule))
            .filter_map(|rule| match register.bound(rule) {
                Bound::To(_) => None,
                other => Some((*rule, other)),
            })
            .collect();
        // Only a `crate::observation::Observation::Control` entry is checked
        // against this taxonomy's own controls: this register reads
        // `controls:`/`obligations:` out of a resolved taxonomy and never a
        // corpus document, so it has no list of declared verifications to
        // check a `crate::observation::Observation::Verification` entry
        // against. That check belongs to whatever reads the corpus graph —
        // see `crate::verification` — and is not silently skipped: an
        // undeclared verification is still a document nothing's `proven_by`
        // reaches, which is a different rule's finding.
        let observation_undeclared = observations
            .entries()
            .iter()
            .filter_map(|entry| match entry {
                crate::observation::Observation::Control { control, .. } => Some(control),
                crate::observation::Observation::Verification { .. } => None,
            })
            .filter(|control| {
                !register
                    .controls
                    .iter()
                    .any(|declared| &declared.id == *control)
            })
            .cloned()
            .collect();
        // An identifier named more than once within its own population (a
        // control or a verification), reported once each: the second (and
        // any later) occurrence is what a reader has to remove, so the first
        // is not named again as its own duplicate. Kept apart by population
        // so that a control id and a verification id never falsely collide.
        let observation_duplicate = crate::observation::duplicate_ids(observations.entries());
        Projection {
            obligations,
            controls,
            unbound,
            observation_problems: observations.problems().to_vec(),
            observation_undeclared,
            observation_duplicate,
            provenance: register.provenance.clone(),
        }
    }

    /// Account this run's suppressed findings to the obligations they name.
    ///
    /// Separate from [`Projection::of`] because of where in a run each half is
    /// available. The dispositions are known before any check runs, and the
    /// findings of [`Projection::findings`] are among the findings the filter
    /// then reads. The inventory exists only after that filter, so a
    /// constructor that took it would run after the findings it produces.
    /// Attribute pending findings to the obligations their rules serve.
    ///
    /// Counted apart from [`Projection::escaped_from`] rather than into it. The
    /// precedence [the assurance model](../../../../docs/spec/assurance-model.md) fixes exists so that three inventories partition the
    /// escaped findings, and one counter for two buckets is the double count it
    /// forbids.
    pub fn pending_from(&mut self, register: &Register, ledger: &crate::adoption::Ledger) {
        for (rule, count) in ledger.by_rule() {
            let Bound::To(obligation) = register.bound(rule) else {
                continue;
            };
            if let Some(disposed) = self.obligations.iter_mut().find(|d| d.id == obligation) {
                disposed.pending += count;
            }
        }
    }

    pub fn escaped_from(&mut self, register: &Register, inventory: &Inventory) {
        for (rule, count) in inventory.by_rule() {
            let Bound::To(obligation) = register.bound(rule) else {
                continue;
            };
            if let Some(disposed) = self.obligations.iter_mut().find(|d| d.id == obligation) {
                disposed.escaped += count;
            }
        }
    }

    /// The two findings [the assurance model](../../../../docs/spec/assurance-model.md) asks the register to make about itself.
    ///
    /// The path is the taxonomy this run read rather than a document, because
    /// neither defect is in the corpus. See [`crate::coverage`] for the
    /// precedent: a rule whose subject is not a document creates no instance
    /// and accounts nothing against the census.
    pub fn findings(&self, source: &str) -> Vec<Finding> {
        let mut findings = Vec::new();
        for obligation in &self.obligations {
            let id = &obligation.id;
            // Why nothing discharges it, which is one of two sentences: no
            // control names it at all, or every control that does names a
            // mechanism this engine cannot run or has not seen run.
            let nothing = match obligation.claimed_only() {
                true => format!(
                    "{}, so nothing discharges it",
                    obligation.unresolved_reason()
                ),
                false => "no control discharges it".to_string(),
            };
            let message = match obligation.disposition() {
                Disposition::Undeclared => Some(format!(
                    "obligation {id} carries no disposition: {nothing}, and it states neither a \
                     gap nor an acceptance"
                )),
                _ if obligation.contradicted() => Some(match obligation.claimed_only() {
                    true => format!(
                        "obligation {id} carries two dispositions: {} claims to discharge it, and \
                         it also states one for itself",
                        obligation.controls.join(", ")
                    ),
                    false => format!(
                        "obligation {id} carries two dispositions: {} discharges it, and it also \
                         states one for itself",
                        obligation.controls.join(", ")
                    ),
                }),
                _ => None,
            };
            let Some(message) = message else { continue };
            findings.push(Finding {
                rule: DISPOSITION,
                // Advisory, like every other rule this engine ships. The assurance model (docs/spec/assurance-model.md)
                // writes "the register is complete by construction, or the
                // build fails", and principle 4 rules that a new check ships
                // advisory whatever it will end at. The control is what
                // promotes it, and CT-REG-1 records that it is advisory today.
                severity: Severity::Warn,
                obligation: None,
                path: source.to_string(),
                line: 0,
                column: 0,
                message,
                // The first clause names the fix that is actually open. Where a
                // control already claims the obligation, the remedy differs by
                // why that control does not discharge: an unimplemented
                // mechanism needs a different name, and an unobserved one needs
                // a snapshot naming it, not a rewrite. Where the obligation has
                // no control at all, "give it a control" is advice the author
                // has taken, and the mechanism is the edit.
                remediation: format!(
                    "{}, or state `disposition: {{gap: {{owner: …}}}}` or `disposition: \
                     {{unverifiable: {{reasoning: …}}}}` on it, and exactly one of the three",
                    match obligation.claimed_only() {
                        true => {
                            let mut clauses = Vec::new();
                            if !obligation.unimplemented.is_empty() {
                                clauses.push(format!(
                                    "name a mechanism this engine implements on {}",
                                    obligation.unimplemented.join(", ")
                                ));
                            }
                            if !obligation.unobserved.is_empty() {
                                clauses.push(format!(
                                    "add an entry for {} to `.headwater/observations.yml` \
                                     naming the commit it ran against, e.g. `{}: {{commit: \
                                     <sha>}}`",
                                    obligation.unobserved.join(", "),
                                    obligation.unobserved[0]
                                ));
                            }
                            clauses.join(", or ")
                        }
                        false => "give the obligation a control that discharges it".to_string(),
                    }
                ),
                patch: None,
            });
        }
        for control in &self.controls {
            let Mechanism::Unimplemented(mechanism) = &control.mechanism else {
                continue;
            };
            let message = format!(
                "control {} names the mechanism {mechanism}, which this engine does not \
                 implement, so nothing discharges {}",
                control.id,
                control.discharges.join(", ")
            );
            // A package control's remedy is a later engine, because the
            // adopter cannot edit it. An overlay control, and every control
            // where the caller took no reading, keeps the edit (#2228).
            let (message, remediation) = match self
                .provenance
                .as_ref()
                .and_then(|provenance| provenance.package_text(&control.id, mechanism))
            {
                Some((tail, remediation)) => (format!("{message}{tail}"), remediation),
                None => (
                    message,
                    "name a rule this engine carries, or a phase of it, or a mechanism \
                     outside it under a prefix this engine does not read"
                        .to_string(),
                ),
            };
            findings.push(Finding {
                rule: MECHANISM,
                severity: Severity::Warn,
                obligation: None,
                path: source.to_string(),
                line: 0,
                column: 0,
                message,
                remediation,
                patch: None,
            });
        }
        for problem in &self.observation_problems {
            let (message, remediation) = match problem {
                crate::observation::Problem::File(message) => (
                    message.clone(),
                    "read `.headwater/observations.yml` by hand and repair it, or delete it: an \
                     absent file reads as no observation, and a malformed one should read the \
                     same way rather than silently"
                        .to_string(),
                ),
                crate::observation::Problem::Entry { id, reason, .. } => (
                    format!("`.headwater/observations.yml` names `{id}`, and {reason}"),
                    "remove the entry, or correct its shape".to_string(),
                ),
            };
            findings.push(Finding {
                rule: OBSERVATION,
                severity: Severity::Warn,
                obligation: None,
                path: source.to_string(),
                line: 0,
                column: 0,
                message,
                remediation,
                patch: None,
            });
        }
        for control_id in &self.observation_undeclared {
            findings.push(Finding {
                rule: OBSERVATION,
                severity: Severity::Warn,
                obligation: None,
                path: source.to_string(),
                line: 0,
                column: 0,
                message: format!(
                    "`.headwater/observations.yml` names `{control_id}`, which no control in \
                     this taxonomy declares"
                ),
                remediation: "remove the entry, or correct the control id it names".to_string(),
                patch: None,
            });
        }
        for control_id in &self.observation_duplicate {
            findings.push(Finding {
                rule: OBSERVATION,
                severity: Severity::Warn,
                obligation: None,
                path: source.to_string(),
                line: 0,
                column: 0,
                message: format!(
                    "`.headwater/observations.yml` names `{control_id}` more than once"
                ),
                remediation: "remove every entry for the control but one".to_string(),
                patch: None,
            });
        }
        findings
    }

    /// Obligations at one disposition.
    pub fn at(&self, disposition: Disposition) -> impl Iterator<Item = &Disposed> {
        self.obligations
            .iter()
            .filter(move |o| o.disposition() == disposition)
    }

    /// The severities an obligation of this register carries, in [the assurance model](../../../../docs/spec/assurance-model.md)'s own
    /// order, with the count at each and the number of those verified.
    ///
    /// An obligation that declares no severity is counted under `-`, so the
    /// rows sum to the total whatever a source omitted.
    pub fn by_severity(&self) -> Vec<(&str, usize, usize)> {
        let mut rows: Vec<(&str, usize, usize)> = ["high", "medium", "low", "-"]
            .into_iter()
            .map(|severity| (severity, 0, 0))
            .collect();
        for obligation in &self.obligations {
            let severity = obligation.severity.as_deref().unwrap_or("-");
            let row = match rows.iter_mut().find(|(known, _, _)| *known == severity) {
                Some(row) => row,
                // A severity outside the assurance model's (docs/spec/assurance-model.md) set. The meta-schema refuses one,
                // and this reader refuses nothing, so it is counted where a
                // reader will see it rather than dropped.
                None => {
                    rows.push((severity, 0, 0));
                    rows.last_mut().expect("just pushed")
                }
            };
            row.1 += 1;
            if obligation.disposition() == Disposition::Verified {
                row.2 += 1;
            }
        }
        rows.retain(|(_, count, _)| *count > 0);
        rows
    }

    /// The register as text: the artifact, and the section of the report.
    ///
    /// One rendering rather than two. A summary that a reader sees and an
    /// artifact that a gate reads would be two views of one projection, and
    /// two views of one fact is the drift this whole module is about.
    pub fn render(&self) -> String {
        use std::fmt::Write;
        let mut out = String::new();
        if self.obligations.is_empty() && self.controls.is_empty() {
            return out;
        }
        out.push_str("register\n");
        let counts: Vec<String> = [
            Disposition::Verified,
            Disposition::Gap,
            Disposition::Unverifiable,
            Disposition::Undeclared,
        ]
        .into_iter()
        .map(|disposition| format!("{} {}", self.at(disposition).count(), disposition.name()))
        .collect();
        let _ = writeln!(
            out,
            "  {} obligations: {}",
            self.obligations.len(),
            counts.join(", ")
        );
        for (severity, count, verified) in self.by_severity() {
            let _ = writeln!(out, "  {count:5} {severity}, {verified} verified");
        }

        // The gap list the assurance model (docs/spec/assurance-model.md) asks the coverage report to carry, and the two
        // states beside it. A verified obligation is not listed: the control
        // block below names what discharges each one, and a list of every
        // obligation is a list nobody finishes.
        for obligation in self.obligations.iter().filter(|o| {
            o.disposition() != Disposition::Verified
                || o.contradicted()
                || o.escaped > 0
                || o.pending > 0
        }) {
            let _ = write!(
                out,
                "  {} {}",
                obligation.id,
                obligation.disposition().name()
            );
            // The detail of the disposition the register went with. What an
            // obligation states is in force only where nothing discharges it,
            // so the two arms match the disposition rather than the statement.
            let _ = match (obligation.disposition(), &obligation.stated) {
                (Disposition::Gap, Some(Stated::Gap { owner, target })) => match target {
                    Some(target) => write!(out, ", owner {owner}, target {target}"),
                    None => write!(out, ", owner {owner}, and no target"),
                },
                (Disposition::Unverifiable, Some(Stated::Unverifiable { reasoning })) => {
                    write!(out, ", {reasoning}")
                }
                _ => Ok(()),
            };

            // Why an obligation that a control names is not verified. Without
            // this clause the line reads as an obligation nobody wrote a
            // control for, which is a different defect with a different fix.
            if obligation.claimed_only() {
                let _ = write!(out, ", and {}", obligation.claim_reason());
            }

            // A control claims it and it states a disposition too, so it
            // carries two. Where the control runs, the statement is reported as
            // the second one rather than spelled out, because the control is
            // what the register went with.
            if obligation.contradicted() {
                out.push_str(match (obligation.claimed_only(), &obligation.stated) {
                    (true, _) => ", which is two dispositions",
                    (false, Some(Stated::Gap { .. })) => {
                        ", and it states a gap as well, which is two dispositions"
                    }
                    (false, _) => {
                        ", and it states an acceptance as well, which is two dispositions"
                    }
                });
            }
            let _ = match obligation.escaped {
                0 => Ok(()),
                1 => write!(out, ", 1 finding escaped under it"),
                escaped => write!(out, ", {escaped} findings escaped under it"),
            };
            // Named apart from the line above, because the two are different
            // claims about the same obligation. One says an author hid a
            // finding. The other says the corpus declared the debt, with an
            // owner and a date.
            let _ = match obligation.pending {
                0 => Ok(()),
                1 => write!(out, ", 1 finding is migration-pending under it"),
                pending => write!(out, ", {pending} findings are migration-pending under it"),
            };
            out.push('\n');
        }

        // Control health. The posture and the class are counted apart because
        // they are two vocabularies, which is the whole reason they are two
        // members.
        let _ = writeln!(out, "  {} controls", self.controls.len());
        for (label, mut values) in [
            (
                "posture",
                self.tally(self.controls.iter().map(|c| c.posture.map(Posture::name))),
            ),
            (
                "acts",
                self.tally(self.controls.iter().map(|c| c.acts.as_deref())),
            ),
        ] {
            values.sort_unstable();
            for (value, count) in values {
                let _ = writeln!(out, "  {count:5} {label} {value}");
            }
        }
        for (mechanism, count) in self.mechanisms() {
            let _ = writeln!(out, "  {count:5} {mechanism}");
        }

        // The promotion record. The assurance model (docs/spec/assurance-model.md) asks that the criteria be recorded with
        // the control, so a control with no record is the row that matters and
        // it is printed first.
        let bare = self
            .controls
            .iter()
            .filter(|control| control.promotion.is_none())
            .count();
        if bare > 0 {
            let _ = writeln!(
                out,
                "  {bare:5} with no promotion record, so nothing states what would promote them"
            );
        }
        for name in [
            "with criteria",
            "at a final posture",
            "permanently advisory",
            "producing facts rather than findings",
        ] {
            let count = self
                .controls
                .iter()
                .filter(|control| control.promotion.as_ref().is_some_and(|p| p.name() == name))
                .count();
            if count > 0 {
                let _ = writeln!(out, "  {count:5} {name}");
            }
        }

        // The assurance model (docs/spec/assurance-model.md) fixes a precedence over three inventories "so the three
        // inventories partition the escaped findings, and no finding is counted
        // three times". Two of the three reach a finding. The one that does not
        // is printed as absent rather than left out, because a partition with a
        // silent member is one a reader cannot check.
        //
        // The waiver mechanism itself ships: `headwater conformance` reads the
        // waivers a consumer declares and honors a live one. What no reader has
        // is the other population. Distribution and federation (docs/spec/distribution-and-federation.md) gives one mechanism two populations —
        // a waiver may name a conformance rule or a check rule — and only the
        // first reader exists. So the line names the reader rather than the
        // mechanism, because "no waiver mechanism exists" stopped being true the
        // day `conformance` shipped and this account would have gone on saying
        // it.
        //
        // The two numbers come from two counters that no code adds together,
        // which is what makes this line a partition a reader can audit rather
        // than a sentence about one.
        let escaped: usize = self.obligations.iter().map(|o| o.escaped).sum();
        let pending: usize = self.obligations.iter().map(|o| o.pending).sum();
        let _ = writeln!(
            out,
            "  escaped findings, in the precedence the assurance model fixes: no waiver reaches a check \
             finding, {pending} migration-pending, {escaped} suppressed"
        );

        // A rule that reaches no obligation. The line is printed when there are
        // none for the reason the suppression inventory prints its one shelf: a
        // reader who has to ask whether the report ran cannot read a silence as
        // an answer.
        match self.unbound.is_empty() {
            true => out.push_str("  every rule this engine carries reaches one obligation\n"),
            false => {
                for (rule, bound) in &self.unbound {
                    let _ = match bound {
                        Bound::Unnamed => {
                            writeln!(out, "  {rule} reaches no obligation, so it names none")
                        }
                        Bound::Several(obligations) => writeln!(
                            out,
                            "  {rule} reaches {}, and a finding names one obligation, so it \
                             names none",
                            obligations.join(", ")
                        ),
                        Bound::To(_) => Ok(()),
                    };
                }
            }
        }
        out
    }

    /// Each mechanism state and the number of controls in it, in a fixed order
    /// so that two reports line up.
    fn mechanisms(&self) -> Vec<(&'static str, usize)> {
        let mut rows = [
            ("name a rule this engine carries", 0),
            ("name a phase this engine runs", 0),
            ("name a mechanism this engine does not implement", 0),
            ("name a mechanism outside this engine", 0),
        ];
        for control in &self.controls {
            rows[match control.mechanism {
                Mechanism::Rule(_) => 0,
                Mechanism::Phase(_) => 1,
                Mechanism::Unimplemented(_) => 2,
                Mechanism::External(_) => 3,
            }]
            .1 += 1;
        }
        rows.into_iter().filter(|(_, count)| *count > 0).collect()
    }

    /// One member of a control, counted by value. A control that declares none
    /// is counted under `-`, for the reason [`Projection::by_severity`] counts
    /// one there.
    fn tally<'a>(&self, values: impl Iterator<Item = Option<&'a str>>) -> Vec<(&'a str, usize)> {
        let mut counts: Vec<(&str, usize)> = Vec::new();
        for value in values {
            let value = value.unwrap_or("-");
            match counts.iter_mut().find(|(known, _)| *known == value) {
                Some((_, count)) => *count += 1,
                None => counts.push((value, 1)),
            }
        }
        counts
    }
}

/// The verb form for a list of that length. A report that says "CT-1, CT-2
/// claims" is a report somebody has to read twice.
fn verb(count: usize, one: &'static str, many: &'static str) -> &'static str {
    match count {
        1 => one,
        _ => many,
    }
}

fn read_obligation(id: &str, value: &Value, span: Span) -> Result<Obligation, DeclarationError> {
    let map = value.as_map().ok_or_else(|| DeclarationError {
        message: format!(
            "obligation `{id}` is {}, and an obligation is a mapping",
            value.kind_name()
        ),
        span,
    })?;
    let statement = scalar(map, "statement").ok_or_else(|| DeclarationError {
        message: format!("obligation `{id}` states no invariant, so nothing can serve it"),
        span,
    })?;
    Ok(Obligation {
        id: id.to_string(),
        statement,
        severity: scalar(map, "severity"),
        disposition: read_disposition(id, map)?,
        span,
    })
}

/// The disposition an obligation states, or `None` where it states none.
///
/// The meta-schema owns the shape and this reads what a report needs, which is
/// the posture of every reader in this crate. One thing is refused here and not
/// there, because it is not a shape: `verified` is a value no obligation may
/// declare. The meta-schema expresses that by omitting the key, and a source
/// that writes it reaches this function as an unknown key rather than as a
/// disposition. Saying so by name is worth one branch, because the author who
/// wrote it is asking a reasonable question and the answer is a rule.
fn read_disposition(id: &str, map: &Mapping) -> Result<Option<Stated>, DeclarationError> {
    let Some(node) = map.get("disposition") else {
        return Ok(None);
    };
    let Some(stated) = node.value.as_map() else {
        return Err(DeclarationError {
            message: format!(
                "the disposition of obligation `{id}` is {}, and it names one of `gap` and \
                 `unverifiable`",
                node.value.kind_name()
            ),
            span: node.span,
        });
    };
    if let Some(gap) = stated.get("gap").and_then(|node| node.value.as_map()) {
        let owner = scalar(gap, "owner").ok_or_else(|| DeclarationError {
            message: format!(
                "the gap of obligation `{id}` names no owner, and the assurance model tracks a gap with one"
            ),
            span: node.span,
        })?;
        return Ok(Some(Stated::Gap {
            owner,
            target: scalar(gap, "target"),
        }));
    }
    if let Some(accepted) = stated
        .get("unverifiable")
        .and_then(|node| node.value.as_map())
    {
        let reasoning = scalar(accepted, "reasoning").ok_or_else(|| DeclarationError {
            message: format!(
                "obligation `{id}` is accepted as unverifiable and records no reasoning, which \
                 is the half of that disposition the assurance model asks for"
            ),
            span: node.span,
        })?;
        return Ok(Some(Stated::Unverifiable { reasoning }));
    }
    Err(DeclarationError {
        message: match stated.get("verified").is_some() {
            true => format!(
                "obligation `{id}` declares itself verified, and no obligation may. Verified \
                 follows from a control that discharges it, and a second place to write the \
                 binding is what the register exists to prevent"
            ),
            false => format!(
                "the disposition of obligation `{id}` names neither `gap` nor `unverifiable`"
            ),
        },
        span: node.span,
    })
}

/// The promotion record of a control, or `None` where it records nothing.
fn read_promotion(id: &str, map: &Mapping) -> Result<Option<Promotion>, DeclarationError> {
    let Some(node) = map.get("promotion") else {
        return Ok(None);
    };
    let Some(record) = node.value.as_map() else {
        return Err(DeclarationError {
            message: format!(
                "the promotion record of control `{id}` is {}, and it names one of `criteria`, \
                 `final_posture`, `permanently_advisory` and `produces_facts`",
                node.value.kind_name()
            ),
            span: node.span,
        });
    };
    if let Some(criteria) = record.get("criteria").and_then(|node| node.value.as_map()) {
        let missing = |member: &str| {
            DeclarationError {
            message: format!(
                "the promotion criteria of control `{id}` state no {member}, and the assurance model names it"
            ),
            span: node.span,
        }
        };
        return Ok(Some(Promotion::Criteria {
            window: scalar(criteria, "window").ok_or_else(|| missing("observation window"))?,
            threshold: scalar(criteria, "threshold").ok_or_else(|| missing("threshold"))?,
            sample: scalar(criteria, "sample").ok_or_else(|| missing("adjudicated sample"))?,
        }));
    }
    for (key, build) in [
        (
            "final_posture",
            (|reasoning| Promotion::FinalPosture { reasoning }) as fn(String) -> Promotion,
        ),
        ("permanently_advisory", |reasoning| {
            Promotion::PermanentlyAdvisory { reasoning }
        }),
        ("produces_facts", |reasoning| Promotion::ProducesFacts {
            reasoning,
        }),
    ] {
        let Some(exemption) = record.get(key).and_then(|node| node.value.as_map()) else {
            continue;
        };
        let reasoning = scalar(exemption, "reasoning").ok_or_else(|| DeclarationError {
            message: format!(
                "control `{id}` is off the promotion path under `{key}` and records no \
                 reasoning, which leaves the assertion of taste that the assurance model refuses"
            ),
            span: node.span,
        })?;
        return Ok(Some(build(reasoning)));
    }
    Err(DeclarationError {
        message: format!(
            "the promotion record of control `{id}` names none of `criteria`, `final_posture`, \
             `permanently_advisory` and `produces_facts`"
        ),
        span: node.span,
    })
}

fn read_control(id: &str, value: &Value, span: Span) -> Result<Control, DeclarationError> {
    let map = value.as_map().ok_or_else(|| DeclarationError {
        message: format!(
            "control `{id}` is {}, and a control is a mapping",
            value.kind_name()
        ),
        span,
    })?;
    let mechanism = scalar(map, "mechanism").ok_or_else(|| DeclarationError {
        message: format!("control `{id}` names no mechanism, so nothing discharges through it"),
        span,
    })?;
    // A control that discharges nothing is a control that binds nothing, and
    // the resolver reports it. Reading it as an empty list keeps one report of
    // that fact rather than two.
    let discharges = map
        .get("discharges")
        .and_then(|node| node.value.as_seq())
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.value.as_scalar().map(|scalar| scalar.text.clone()))
                .collect()
        })
        .unwrap_or_default();
    let posture = match scalar(map, "posture") {
        None => None,
        Some(text) => Some(Posture::read(&text).ok_or_else(|| DeclarationError {
            message: format!(
                "control `{id}` declares posture `{text}`, and a posture is `advisory` or \
                 `blocking`"
            ),
            span,
        })?),
    };
    let mut spares: Vec<Spare> = Vec::new();
    for item in map
        .get("spares")
        .and_then(|node| node.value.as_seq())
        .into_iter()
        .flatten()
    {
        // Two `leading_white_space` items are one spare over both lists.
        match (
            read_spare(id, item, span)?,
            spares.iter_mut().find_map(|known| match known {
                Spare::LeadingWhiteSpace(patterns) => Some(patterns),
                _ => None,
            }),
        ) {
            (Spare::LeadingWhiteSpace(more), Some(patterns)) => {
                for pattern in more {
                    if !patterns.contains(&pattern) {
                        patterns.push(pattern);
                    }
                }
            }
            (spare, _) => {
                if !spares.contains(&spare) {
                    spares.push(spare);
                }
            }
        }
    }
    // `existing` re-reads a rule over the prior version of one document, and a
    // change supplies one document at a time. So a rule that reads an edge, a
    // neighbourhood or the corpus cannot say what stood, and the declaration
    // is refused rather than read as a gate that spares everything (#2103).
    if spares.contains(&Spare::Existing) {
        let grain = mechanism.strip_prefix(CHECK).and_then(crate::grain_of);
        match grain {
            Some(crate::scope::Grain::Document) => {}
            Some(grain) => {
                return Err(DeclarationError {
                    message: format!(
                        "control `{id}` spares `existing`, and its rule `{rule}` reads one {scope} \
                         at a time. `existing` compares one document with its prior version, so \
                         it is admitted only on a rule that reads one document at a time",
                        rule = mechanism.strip_prefix(CHECK).unwrap_or(&mechanism),
                        scope = grain.name(),
                    ),
                    span,
                })
            }
            None => {
                return Err(DeclarationError {
                    message: format!(
                        "control `{id}` spares `existing`, and its mechanism `{mechanism}` names \
                         no rule of this engine. `existing` is admitted only on a rule that reads \
                         one document at a time"
                    ),
                    span,
                })
            }
        }
    }
    Ok(Control {
        id: id.to_string(),
        mechanism,
        discharges,
        posture,
        acts: scalar(map, "acts"),
        promotion: read_promotion(id, map)?,
        spares,
        span,
    })
}

fn scalar(map: &Mapping, key: &str) -> Option<String> {
    map.get(key)
        .and_then(|node| node.value.as_scalar())
        .map(|scalar| scalar.text.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn register(source: &str) -> Register {
        let root = headwater_yaml::load(source).expect("the source loads");
        Register::read(root.value.as_map().expect("a mapping")).expect("the register reads")
    }

    /// What this reader refuses, as one string. Every refusal here is about a
    /// declaration it cannot use rather than about a shape, which the
    /// meta-schema owns.
    fn refusal(source: &str) -> String {
        let root = headwater_yaml::load(source).expect("the source loads");
        Register::read(root.value.as_map().expect("a mapping"))
            .expect_err("the register is refused")
            .iter()
            .map(|error| error.message.clone())
            .collect::<Vec<String>>()
            .join("\n")
    }

    const ONE: &str = "\
obligations:
  OB-REL-1:
    statement: A relation that requires reciprocity is declared at both ends
    severity: medium
controls:
  CT-REL-1:
    mechanism: check:relation.reciprocity.missing
    discharges: [OB-REL-1]
";

    #[test]
    fn a_rule_reaches_its_obligation_through_the_control_that_names_it() {
        let register = register(ONE);
        assert_eq!(
            register.bound("relation.reciprocity.missing"),
            Bound::To("OB-REL-1".to_string())
        );
        assert_eq!(
            register.obligation("OB-REL-1").map(|o| o.severity.clone()),
            Some(Some("medium".to_string()))
        );
    }

    /// A rule that no control names is the gap [the assurance model](../../../../docs/spec/assurance-model.md) describes, and it reads
    /// as one rather than as a rule bound to nothing in particular.
    #[test]
    fn a_rule_that_no_control_names_is_unnamed() {
        assert_eq!(
            register(ONE).bound("shelf.placement_is_primary"),
            Bound::Unnamed
        );
    }

    /// A mechanism that names no rule of this engine binds nothing, and it is
    /// not an error: [the assurance model](../../../../docs/spec/assurance-model.md) declares scheduled and hook mechanisms too.
    #[test]
    fn a_mechanism_that_is_not_a_check_binds_nothing() {
        let register = register(
            "controls:\n  CT-1:\n    mechanism: scheduled:staleness-sweep\n    discharges: [OB-3]\n",
        );
        assert_eq!(register.bound("staleness-sweep"), Bound::Unnamed);
    }

    /// [The assurance model](../../../../docs/spec/assurance-model.md) gives a finding one obligation field. Two are not one, so the
    /// engine names both and binds neither, which is what it does when two
    /// anchor kinds claim one string.
    #[test]
    fn two_obligations_on_one_rule_bind_neither() {
        let register = register(
            "controls:\n  CT-1:\n    mechanism: check:r\n    discharges: [OB-1]\n  \
             CT-2:\n    mechanism: check:r\n    discharges: [OB-2]\n",
        );
        assert_eq!(
            register.bound("r"),
            Bound::Several(vec!["OB-1".to_string(), "OB-2".to_string()])
        );
    }

    /// The disposition an obligation states, and the one value it may never
    /// state. `verified` follows from a control, so a source that writes it is
    /// asking for a second place to keep the binding.
    #[test]
    fn an_obligation_states_a_gap_or_an_acceptance_and_never_verified() {
        let register = register(
            "obligations:\n  \
             OB-1:\n    statement: s\n    disposition: {gap: {owner: o, target: t}}\n  \
             OB-2:\n    statement: s\n    disposition: {unverifiable: {reasoning: r}}\n",
        );
        assert_eq!(
            register
                .obligation("OB-1")
                .and_then(|o| o.disposition.clone()),
            Some(Stated::Gap {
                owner: "o".to_string(),
                target: Some("t".to_string()),
            })
        );
        assert_eq!(
            register
                .obligation("OB-2")
                .and_then(|o| o.disposition.clone()),
            Some(Stated::Unverifiable {
                reasoning: "r".to_string(),
            })
        );

        let refused =
            refusal("obligations:\n  OB-1:\n    statement: s\n    disposition: {verified: {}}\n");
        assert!(refused.contains("declares itself verified"), "{refused}");
    }

    /// A gap with no owner is not the gap [the assurance model](../../../../docs/spec/assurance-model.md) describes, and an acceptance
    /// with no reasoning is not the acceptance it describes either.
    #[test]
    fn each_disposition_carries_the_half_spec_4_asks_for() {
        assert!(
            refusal("obligations:\n  OB-1:\n    statement: s\n    disposition: {gap: {}}\n")
                .contains("names no owner")
        );
        assert!(refusal(
            "obligations:\n  OB-1:\n    statement: s\n    disposition: {unverifiable: {}}\n"
        )
        .contains("records no reasoning"));
    }

    /// A phase discharges an obligation by running, and it binds no finding.
    /// Both halves matter: the register calls the obligation verified, and
    /// `bound` still reports that no rule reaches it.
    #[test]
    fn a_phase_discharges_an_obligation_and_binds_no_finding() {
        let register = register(
            "obligations:\n  OB-1:\n    statement: s\n\
             controls:\n  CT-1:\n    mechanism: phase:census.classification\n    \
             discharges: [OB-1]\n",
        );
        assert_eq!(
            register.mechanism(&register.controls[0]),
            Mechanism::Phase("census.classification".to_string())
        );
        assert_eq!(register.bound("census.classification"), Bound::Unnamed);
        let projection = Projection::of(&register, &crate::observation::Observations::empty());
        assert_eq!(
            projection.obligations[0].disposition(),
            Disposition::Verified
        );
        assert!(projection.findings("t.yml").is_empty());
    }

    /// The two ways a taxonomy gives an obligation something other than one
    /// disposition, and the one way a control names a mechanism that nothing
    /// implements. [The assurance model](../../../../docs/spec/assurance-model.md) calls all three findings.
    #[test]
    fn the_register_reports_what_spec_4_calls_a_finding_about_itself() {
        let register = register(
            "obligations:\n  \
             OB-1:\n    statement: s\n  \
             OB-2:\n    statement: s\n    disposition: {gap: {owner: o}}\n  \
             OB-3:\n    statement: s\n\
             controls:\n  \
             CT-1:\n    mechanism: check:coverage.document_unchecked\n    discharges: [OB-2]\n  \
             CT-2:\n    mechanism: check:no.such.rule\n    discharges: [OB-3]\n",
        );
        let projection = Projection::of(&register, &crate::observation::Observations::empty());
        let findings = projection.findings("t.yml");
        let messages: Vec<&str> = findings.iter().map(|f| f.message.as_str()).collect();
        assert_eq!(findings.len(), 4, "{messages:?}");
        assert!(messages[0].contains("OB-1 carries no disposition"));
        assert!(messages[1].contains("OB-2 carries two dispositions"));
        // Two findings for OB-3, and they say different things. The control is
        // broken, and the obligation it names is consequently undisposed.
        assert!(messages[2].contains("OB-3 carries no disposition"));
        assert!(messages[3].contains("does not implement"));
        assert!(findings.iter().all(|f| f.path == "t.yml"));
    }

    /// A control this engine cannot run discharges nothing, so the obligation
    /// it names is not verified.
    ///
    /// An earlier edition read `verified` off the existence of a control. A
    /// mechanism name that reaches no code then moved an obligation to
    /// verified, while the run reported in the same breath that nothing
    /// discharges it. Both halves are asserted here: the disposition, and the
    /// second finding that the register owes a reader who sees it.
    #[test]
    fn a_control_this_engine_cannot_run_verifies_nothing() {
        let register = register(
            "obligations:\n  OB-1:\n    statement: s\n\
             controls:\n  CT-1:\n    mechanism: check:no.such.rule\n    discharges: [OB-1]\n",
        );
        let projection = Projection::of(&register, &crate::observation::Observations::empty());
        let disposed = &projection.obligations[0];
        assert_eq!(disposed.controls, vec!["CT-1".to_string()]);
        assert_eq!(disposed.unimplemented, vec!["CT-1".to_string()]);
        assert!(!disposed.discharged());
        assert_eq!(disposed.disposition(), Disposition::Undeclared);

        let messages: Vec<String> = projection
            .findings("t.yml")
            .into_iter()
            .map(|finding| finding.message)
            .collect();
        assert!(
            messages[0].contains(
                "OB-1 carries no disposition: CT-1 names a mechanism this engine does not \
                 implement, so nothing discharges it"
            ),
            "{messages:?}"
        );
        assert!(
            messages[1].contains("control CT-1 names the mechanism"),
            "{messages:?}"
        );
        assert!(
            projection.render().contains("1 obligations: 0 verified"),
            "{}",
            projection.render()
        );
    }

    /// A register with one unrunnable control, `CT-1`, and the provenance a
    /// caller read: a package at a fixed engine version, with `overlay` as
    /// the controls whose mechanism the overlay writes.
    fn provenanced(requires_engine: Option<&str>, overlay: &[&str]) -> Register {
        let mut register = register(
            "obligations:\n  OB-1:\n    statement: s\n\
             controls:\n  CT-1:\n    mechanism: check:no.such.rule\n    discharges: [OB-1]\n",
        );
        register.provenance = Some(Provenance {
            engine: "9.9.9-fixture".to_string(),
            package: "acme/pkg".to_string(),
            version: Some("1.2.0".to_string()),
            requires_engine: requires_engine.map(str::to_string),
            overlay: overlay.iter().map(|id| id.to_string()).collect(),
            manifest: None,
        });
        register
    }

    fn mechanism_finding(register: &Register) -> Finding {
        Projection::of(register, &crate::observation::Observations::empty())
            .findings("t.yml")
            .into_iter()
            .find(|finding| finding.rule == MECHANISM)
            .expect("one mechanism finding")
    }

    /// The package case (#2228): an adopter cannot edit a control a package
    /// declares, so the finding names the package, the engine's version and
    /// the package's range, and its remedy opens with a later engine.
    #[test]
    fn a_package_control_this_engine_cannot_run_names_the_engine_and_the_range() {
        let finding = mechanism_finding(&provenanced(Some(">=1.0 <2"), &[]));
        assert_eq!(
            finding.message,
            "control CT-1 names the mechanism check:no.such.rule, which this engine does not \
             implement, so nothing discharges OB-1. The package acme/pkg 1.2.0 declares the \
             control and requires an engine in `>=1.0 <2`, and this engine is 9.9.9-fixture"
        );
        assert!(
            finding
                .remediation
                .starts_with("a later engine than 9.9.9-fixture may implement check:no.such.rule"),
            "{}",
            finding.remediation
        );
        let unranged = mechanism_finding(&provenanced(None, &[]));
        assert!(
            unranged
                .message
                .ends_with("declares the control and states no `requires_engine`, and this engine is 9.9.9-fixture"),
            "{}",
            unranged.message
        );
    }

    /// The overlay case (#2228): a control whose mechanism the overlay writes
    /// is the adopter's to edit, so the text is today's byte for byte, and so
    /// is the text where no provenance was read.
    #[test]
    fn an_overlay_control_this_engine_cannot_run_keeps_its_remediation() {
        let today = "name a rule this engine carries, or a phase of it, or a mechanism outside \
                     it under a prefix this engine does not read";
        let overlay = mechanism_finding(&provenanced(Some(">=1.0 <2"), &["CT-1"]));
        let unread = mechanism_finding(&register(
            "obligations:\n  OB-1:\n    statement: s\n\
             controls:\n  CT-1:\n    mechanism: check:no.such.rule\n    discharges: [OB-1]\n",
        ));
        for finding in [&overlay, &unread] {
            assert_eq!(finding.remediation, today);
            assert_eq!(
                finding.message,
                "control CT-1 names the mechanism check:no.such.rule, which this engine does \
                 not implement, so nothing discharges OB-1"
            );
        }
    }

    /// Every overlay shape that writes a control's `mechanism` names the
    /// control, and one that writes another field of it does not.
    #[test]
    fn the_overlay_names_each_control_whose_mechanism_it_writes() {
        let overlay = headwater_yaml::load(
            "add:\n  controls.CT-A:\n    mechanism: check:a\n  \
             controls:\n    CT-B:\n      mechanism: check:b\n  \
             kinds.x.purpose: p\n\
             override:\n  controls.CT-C.mechanism: check:c\n  controls.CT-D.posture: blocking\n\
             add_to:\n  controls.CT-E.acts: [detective]\n",
        )
        .expect("the overlay loads");
        let named = Provenance::overlay_mechanisms(overlay.value.as_map().expect("a mapping"));
        assert_eq!(
            named.into_iter().collect::<Vec<_>>(),
            vec!["CT-A".to_string(), "CT-B".to_string(), "CT-C".to_string()]
        );
    }

    /// One runnable control among unrunnable ones still discharges it, and the
    /// obligation is verified. The `MECHANISM` finding is what reports the
    /// other control, and a disposition that read the worst of the set would
    /// report a defect the obligation does not have.
    #[test]
    fn one_control_this_engine_runs_is_enough() {
        let register = register(
            "obligations:\n  OB-1:\n    statement: s\n\
             controls:\n  \
             CT-1:\n    mechanism: check:no.such.rule\n    discharges: [OB-1]\n  \
             CT-2:\n    mechanism: check:coverage.document_unchecked\n    discharges: [OB-1]\n",
        );
        let projection = Projection::of(&register, &crate::observation::Observations::empty());
        assert_eq!(
            projection.obligations[0].disposition(),
            Disposition::Verified
        );
        assert_eq!(projection.findings("t.yml").len(), 1, "the mechanism only");
    }

    /// An obligation that states a gap, and whose only control this engine
    /// cannot run, takes the gap. The gap is now the true reading, and the
    /// contradiction is still reported: the taxonomy wrote the binding twice,
    /// and that is a defect of the text rather than of this run.
    #[test]
    fn a_stated_gap_stands_where_the_control_that_claims_it_cannot_run() {
        let register = register(
            "obligations:\n  OB-1:\n    statement: s\n    disposition: {gap: {owner: o}}\n\
             controls:\n  CT-1:\n    mechanism: check:no.such.rule\n    discharges: [OB-1]\n",
        );
        let projection = Projection::of(&register, &crate::observation::Observations::empty());
        assert_eq!(projection.obligations[0].disposition(), Disposition::Gap);
        assert!(projection.obligations[0].contradicted());
        let rendered = projection.render();
        assert!(
            rendered.contains(
                "OB-1 gap, owner o, and no target, and CT-1 claims to discharge it under a \
                 mechanism this engine does not implement, which is two dispositions"
            ),
            "{rendered}"
        );
    }

    /// A mechanism under a prefix this engine does not read is not the
    /// MECHANISM finding. [The assurance model](../../../../docs/spec/assurance-model.md) declares scheduled and hook mechanisms, and
    /// naming one is legitimate. It is not, on its own, verified either: the
    /// obligation here states a gap so the one finding this test is about is
    /// isolated from the DISPOSITION finding an unobserved, undeclared
    /// obligation would also carry, which is a separate test's case.
    #[test]
    fn a_mechanism_outside_this_engine_is_not_a_mechanism_finding() {
        let register = register(
            "obligations:\n  OB-1:\n    statement: s\n    disposition: \
             {gap: {owner: o}}\n\
             controls:\n  CT-1:\n    mechanism: scheduled:staleness-sweep\n    \
             discharges: [OB-1]\n",
        );
        let projection = Projection::of(&register, &crate::observation::Observations::empty());
        let findings = projection.findings("t.yml");
        assert!(findings.iter().all(|f| f.rule != MECHANISM), "{findings:?}");
    }

    /// The issue's own repro: a control naming a mechanism outside this
    /// engine, with no committed observation, discharges nothing. Before this
    /// test the register moved such an obligation to `verified` on the
    /// strength of the declaration alone, with nothing read to say the
    /// mechanism had ever run, and the obligation appeared nowhere in the
    /// report by name (#934).
    #[test]
    fn an_external_mechanism_with_no_observation_is_not_verified() {
        let register = register(
            "obligations:\n  OB-EXT-BARE:\n    statement: s\n  \
             OB-EXT-1:\n    statement: s\n\
             controls:\n  CT-EXT-1:\n    mechanism: ci:nightly-suite\n    \
             discharges: [OB-EXT-1]\n",
        );
        let observed = Projection::of(&register, &crate::observation::Observations::empty());
        let ob_ext_1 = observed
            .obligations
            .iter()
            .find(|o| o.id == "OB-EXT-1")
            .expect("OB-EXT-1 is in the projection");
        assert_ne!(ob_ext_1.disposition(), Disposition::Verified);
        assert_eq!(ob_ext_1.unobserved, vec!["CT-EXT-1".to_string()]);
        // The register names it, and not only a tally with no obligation
        // attached to it.
        assert!(
            observed.render().contains("OB-EXT-1"),
            "{}",
            observed.render()
        );

        // A committed snapshot naming the control moves the same obligation to
        // `verified`, with no edit to any declaration: the run-time-fact
        // property [`Disposed::unobserved`] states for itself.
        let seen =
            crate::observation::Observations::of(vec![crate::observation::Observation::Control {
                control: "CT-EXT-1".to_string(),
                commit: "788885a9".to_string(),
            }]);
        let projection = Projection::of(&register, &seen);
        let ob_ext_1 = projection
            .obligations
            .iter()
            .find(|o| o.id == "OB-EXT-1")
            .expect("OB-EXT-1 is in the projection");
        assert_eq!(ob_ext_1.disposition(), Disposition::Verified);
    }

    /// The DISPOSITION finding's remediation names the control it tells the
    /// author to fix. Before this test the join read `unimplemented` alone,
    /// so an obligation claimed only by an unobserved (rather than an
    /// unimplemented) control got a remediation naming no control at all.
    #[test]
    fn the_disposition_remediation_names_an_unobserved_control() {
        let register = register(
            "obligations:\n  OB-EXT-1:\n    statement: s\n\
             controls:\n  CT-EXT-1:\n    mechanism: ci:nightly-suite\n    \
             discharges: [OB-EXT-1]\n",
        );
        let projection = Projection::of(&register, &crate::observation::Observations::empty());
        let findings = projection.findings("t.yml");
        let disposition = findings
            .iter()
            .find(|f| f.rule == DISPOSITION)
            .expect("the obligation carries no disposition, so DISPOSITION fires");
        assert!(
            disposition.remediation.contains("CT-EXT-1"),
            "{}",
            disposition.remediation
        );
        assert!(
            disposition
                .remediation
                .contains(".headwater/observations.yml"),
            "an unobserved control's remediation should name the file an author writes to \
             fix it: {}",
            disposition.remediation
        );
    }

    /// The observation snapshot is unreadable, malformed, or names a control
    /// nothing declares: three ways today's silence was a bug rather than a
    /// feature, and [`OBSERVATION`] is what turns each into a finding a reader
    /// can act on instead of a lower count with no reason attached.
    #[test]
    fn an_unreadable_snapshot_is_a_finding_and_not_a_silent_empty_read() {
        let register = register(
            "obligations:\n  OB-EXT-1:\n    statement: s\n\
             controls:\n  CT-EXT-1:\n    mechanism: ci:nightly-suite\n    \
             discharges: [OB-EXT-1]\n",
        );
        let malformed = crate::observation::Observations::malformed_for_test(
            "the snapshot did not parse".to_string(),
        );
        let projection = Projection::of(&register, &malformed);
        // Fail-safe direction: a snapshot this reader could not use discharges
        // nothing, the same as an absent one, rather than being trusted.
        let disposed = &projection.obligations[0];
        assert_ne!(disposed.disposition(), Disposition::Verified);
        let findings = projection.findings("t.yml");
        let observation = findings
            .iter()
            .find(|f| f.rule == OBSERVATION)
            .expect("an unreadable snapshot is a finding, not silence");
        assert!(
            observation.message.contains("the snapshot did not parse"),
            "{}",
            observation.message
        );
    }

    /// An entry that names a control no control declaration in this taxonomy
    /// carries is silent today: it never discharges anything, and nothing
    /// says the entry is pointed at nothing.
    #[test]
    fn an_entry_naming_an_undeclared_control_is_a_finding() {
        let register = register(
            "obligations:\n  OB-EXT-1:\n    statement: s\n\
             controls:\n  CT-EXT-1:\n    mechanism: ci:nightly-suite\n    \
             discharges: [OB-EXT-1]\n",
        );
        let observations = crate::observation::Observations::of(vec![
            crate::observation::Observation::Control {
                control: "CT-EXT-1".to_string(),
                commit: "788885a9".to_string(),
            },
            crate::observation::Observation::Control {
                control: "CT-NO-SUCH-CONTROL".to_string(),
                commit: "788885a9".to_string(),
            },
        ]);
        let projection = Projection::of(&register, &observations);
        let findings = projection.findings("t.yml");
        let observation = findings
            .iter()
            .find(|f| f.rule == OBSERVATION)
            .expect("an entry naming an undeclared control is a finding");
        assert!(
            observation.message.contains("CT-NO-SUCH-CONTROL"),
            "{}",
            observation.message
        );
        // The declared control's own entry still discharges: one bad entry
        // does not void a good one.
        let disposed = &projection.obligations[0];
        assert_eq!(disposed.disposition(), Disposition::Verified);
    }

    /// A control named twice by the observation snapshot is a finding rather
    /// than a silent double-push. A literal duplicate key in the file is
    /// already refused by the YAML loader before `Observations::at` sees it
    /// (`observation::tests::a_literal_duplicate_key_is_a_whole_file_problem_via_the_loader`
    /// pins that), so this test provokes the shape that survives that: two
    /// [`crate::observation::Observation`]s of one
    /// [`crate::observation::Observations`] sharing a control, which
    /// [`crate::observation::Observations::of`] does not itself refuse.
    #[test]
    fn a_control_named_twice_by_the_snapshot_is_a_finding() {
        let register = register(
            "obligations:\n  OB-EXT-1:\n    statement: s\n\
             controls:\n  CT-EXT-1:\n    mechanism: ci:nightly-suite\n    \
             discharges: [OB-EXT-1]\n",
        );
        let observations = crate::observation::Observations::of(vec![
            crate::observation::Observation::Control {
                control: "CT-EXT-1".to_string(),
                commit: "aaa".to_string(),
            },
            crate::observation::Observation::Control {
                control: "CT-EXT-1".to_string(),
                commit: "bbb".to_string(),
            },
        ]);
        let projection = Projection::of(&register, &observations);
        let findings = projection.findings("t.yml");
        let observation = findings
            .iter()
            .find(|f| f.rule == OBSERVATION)
            .expect("a control named twice is a finding");
        assert!(
            observation.message.contains("CT-EXT-1"),
            "{}",
            observation.message
        );
        // The control still discharges: a duplicate is a data-quality defect
        // to fix, not grounds to void an otherwise good observation.
        let disposed = &projection.obligations[0];
        assert_eq!(disposed.disposition(), Disposition::Verified);
    }

    /// A promotion record holds exactly one of [the assurance model](../../../../docs/spec/assurance-model.md)'s four cases, and an
    /// exemption with no reasoning is the assertion of taste it refuses.
    #[test]
    fn a_promotion_record_holds_one_case_and_states_its_reason() {
        let register = register(
            "controls:\n  \
             CT-1:\n    mechanism: check:r\n    promotion: {criteria: \
             {window: w, threshold: t, sample: s}}\n  \
             CT-2:\n    mechanism: check:r\n    promotion: {permanently_advisory: \
             {reasoning: r}}\n",
        );
        assert_eq!(
            register.controls[0].promotion,
            Some(Promotion::Criteria {
                window: "w".to_string(),
                threshold: "t".to_string(),
                sample: "s".to_string(),
            })
        );
        assert_eq!(
            register.controls[1].promotion,
            Some(Promotion::PermanentlyAdvisory {
                reasoning: "r".to_string(),
            })
        );
        assert!(refusal(
            "controls:\n  CT-1:\n    mechanism: check:r\n    promotion: {final_posture: {}}\n"
        )
        .contains("records no reasoning"));
        assert!(refusal(
            "controls:\n  CT-1:\n    mechanism: check:r\n    promotion: {criteria: {window: w}}\n"
        )
        .contains("state no threshold"));
    }

    /// A posture is one of two values, an absent one blocks nothing, and any
    /// other value is refused with the control and both admitted values named,
    /// because a misspelled promotion would otherwise leave the gate open
    /// (#2015).
    #[test]
    fn a_posture_is_advisory_or_blocking_and_anything_else_is_refused() {
        let register = register(
            "controls:\n  CT-1:\n    mechanism: check:r\n    posture: blocking\n  \
             CT-2:\n    mechanism: check:r\n    posture: advisory\n  \
             CT-3:\n    mechanism: check:r\n",
        );
        assert_eq!(register.controls[0].posture, Some(Posture::Blocking));
        assert_eq!(register.controls[1].posture, Some(Posture::Advisory));
        assert_eq!(register.controls[2].posture, None);
        let refused = refusal("controls:\n  CT-1:\n    mechanism: check:r\n    posture: blockng\n");
        assert!(
            refused.contains("`CT-1`")
                && refused.contains("`blockng`")
                && refused.contains("`advisory`")
                && refused.contains("`blocking`"),
            "{refused}"
        );
    }

    /// A control spares `white_space` (#2100) or `existing` (#2103), an
    /// absent member spares nothing, and any other value is refused with the
    /// control and both admitted values named.
    #[test]
    fn a_control_spares_white_space_or_existing_and_anything_else_is_refused() {
        let read = register(
            "controls:\n  CT-1:\n    mechanism: check:r\n    posture: blocking\n    \
             spares: [white_space]\n  CT-2:\n    mechanism: check:r\n  CT-3:\n    \
             mechanism: check:voice.forbidden_construction\n    posture: blocking\n    \
             spares: [existing, white_space]\n",
        );
        assert_eq!(read.controls[0].spares, vec![Spare::WhiteSpace]);
        assert!(read.controls[1].spares.is_empty());
        assert_eq!(
            read.controls[2].spares,
            vec![Spare::Existing, Spare::WhiteSpace]
        );
        assert_eq!(Spare::Existing.name(), "existing");
        // `existing` is refused on a rule that does not read one document at
        // a time, and on a mechanism that names no rule of this engine.
        let edge = refusal(
            "controls:\n  CT-1:\n    mechanism: check:relation.target.suspect\n    \
             spares: [existing]\n",
        );
        assert!(
            edge.contains("`CT-1`")
                && edge.contains("`relation.target.suspect`")
                && edge.contains("one edge at a time"),
            "{edge}"
        );
        let external =
            refusal("controls:\n  CT-1:\n    mechanism: ci:lint\n    spares: [existing]\n");
        assert!(external.contains("`ci:lint`"), "{external}");
        let document = register(
            "controls:\n  CT-1:\n    mechanism: check:language.controlled.not_met\n    \
             spares: [existing]\n",
        );
        assert_eq!(document.controls[0].spares, vec![Spare::Existing]);
        let refused =
            refusal("controls:\n  CT-1:\n    mechanism: check:r\n    spares: [whitespace]\n");
        assert!(
            refused.contains("`CT-1`")
                && refused.contains("`whitespace`")
                && refused.contains("`white_space`")
                && refused.contains("`existing`")
                && refused.contains("{leading_white_space: ["),
            "{refused}"
        );
    }

    /// `leading_white_space` is a one-key mapping with at least one file
    /// pattern. Two such items are one spare over both lists, and a spare
    /// covers a re-indent only at a path its patterns match. Bare, empty and
    /// under another key it is refused with the control named (#2278).
    #[test]
    fn a_control_spares_leading_white_space_only_with_its_file_patterns() {
        use crate::spare::Class;
        let read = register(
            "controls:\n  CT-1:\n    mechanism: check:r\n    posture: blocking\n    \
             spares: [white_space, {leading_white_space: [\"**/*.java\"]}, \
             {leading_white_space: [\"**/*.kt\", \"**/*.java\"]}]\n",
        );
        let spares = &read.controls[0].spares;
        assert_eq!(spares.len(), 2, "{spares:?}");
        assert_eq!(spares[0], Spare::WhiteSpace);
        let lead = &spares[1];
        assert_eq!(lead.name(), "leading_white_space");
        assert_eq!(
            *lead,
            Spare::LeadingWhiteSpace(vec![
                headwater_meta::Pattern::new("**/*.java"),
                headwater_meta::Pattern::new("**/*.kt"),
            ])
        );
        assert!(lead.spares_file(Class::LeadingWhiteSpace, "src/A.java"));
        assert!(lead.spares_file(Class::WhiteSpace, "src/B.kt"));
        assert!(!lead.spares_file(Class::LeadingWhiteSpace, "src/a.py"));
        assert!(!lead.spares_file(Class::Content, "src/A.java"));
        assert!(!Spare::WhiteSpace.spares_file(Class::LeadingWhiteSpace, "src/A.java"));
        assert!(!Spare::Existing.spares_file(Class::WhiteSpace, "src/A.java"));
        for (label, spares, said) in [
            ("bare", "[leading_white_space]", "no file pattern"),
            ("empty", "[{leading_white_space: []}]", "no file pattern"),
            (
                "key",
                "[{indentation: [\"**/*.java\"]}]",
                "`{indentation: ...}`",
            ),
        ] {
            let refused = refusal(&format!(
                "controls:\n  CT-1:\n    mechanism: check:r\n    spares: {spares}\n"
            ));
            assert!(
                refused.contains("`CT-1`") && refused.contains(said),
                "{label}: {refused}"
            );
        }
    }

    /// A suppression does not undo a control, so it does not move a
    /// disposition. What it moves is the count a reader of that obligation is
    /// owed.
    #[test]
    fn what_escaped_is_counted_against_the_obligation_and_moves_no_disposition() {
        let register = register(
            "obligations:\n  OB-1:\n    statement: s\n\
             controls:\n  CT-1:\n    mechanism: check:coverage.document_unchecked\n    \
             discharges: [OB-1]\n",
        );
        let mut projection = Projection::of(&register, &crate::observation::Observations::empty());
        projection.escaped_from(&register, &Inventory::default());
        assert_eq!(projection.obligations[0].escaped, 0);
        assert_eq!(
            projection.obligations[0].disposition(),
            Disposition::Verified
        );
    }
}
