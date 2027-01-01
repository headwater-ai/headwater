// SPDX-License-Identifier: Apache-2.0
//! The gate: a published read set, held against a later tree.
//!
//! [The check layer](../../../../docs/spec/check-layer.md#the-read-set-and-what-a-merge-does-to-a-verdict)
//! rules what a gate reads, and this module is that ruling as code. The ruling
//! is one test and it decides four things.
//!
//! **The test is a comparison over listed inputs.** A gate opens the artifact
//! that [`crate::ReadSet`] wrote, and for each `input` line it hashes the file
//! at that path in the tree in front of it. A hash that moved voids the
//! verdict. Nothing else is read. [The check layer](../../../../docs/spec/check-layer.md) asked for a diff of two trees at one
//! time, and
//! [HW-OBL-0028](../../../../docs/obligations/0028-a-run-cannot-report-the-corpus-tree-because-nothing-computes.md)
//! holds why that test cannot ship: a diff of two trees needs a tree, and no
//! run computes one. This test needs neither a tree nor a run.
//!
//! **The clock voids a verdict.** A verdict is about one state of the corpus
//! and one day. The rules that read the injected clock are on `windowed` lines,
//! and a gate asked about a later day than the run's voids the verdict rather
//! than carry a windowed expectation across it.
//!
//! **An expiry voids a verdict on the day after its date.** An adoption task, a
//! suppression directive and an `allow:` entry of the repository file each
//! hold through a date, and the runner applies that date after the cache, so
//! no rule reads the clock for it and no `windowed` line follows from it. Each
//! one is on an `expires` line. A gate asked about a day on which such an
//! allowance is in another state than on the run's day voids the verdict and
//! names the allowance and its date. The date is inclusive: the verdict
//! carries on that day and voids on the next. A conformance waiver is on such
//! a line too, and a gate names it and voids nothing over it, because no check
//! reads a waiver. See [`Verdict::waivers`].
//!
//! **Membership of the census is an input, and no list of members carries it.**
//! This is the decision that limits the whole test, so this module states it
//! twice: once in [`Verdict::render`], on every run, and once here.
//!
//! A read set is a list of `(path, digest)` pairs, and a pair is a member. The
//! list therefore records what the run read and never records that those were
//! all there was. Two consequences follow, and they are different sizes.
//!
//! The small one is that a verdict about a listed document is exactly as good
//! as it looks: the bytes are there to compare, so the gate decides it. The
//! large one is that a document the tree gained is on no list, so it moves no
//! hash. Such a document generates instances that this run never held, and the
//! gate cannot see one of them. So the gate reports the reach of its own
//! answer, and it never reports that a corpus is green.
//!
//! A **barrier** is where that limit consumes the answer entirely. A
//! corpus-grained instance decides its verdict from the extent of the census
//! rather than from the contents of any member: `identifier.claimed_twice`
//! fires on the *presence of a second claimant*, so its verdict rests on the
//! absence of a document. A comparison over listed inputs reports that such a
//! verdict survives a merge that added the second claimant, and it is wrong
//! every time. So a barrier never carries, whatever the listed hashes did.
//!
//! [The check layer](../../../../docs/spec/check-layer.md#the-read-set-and-what-a-merge-does-to-a-verdict)
//! fixes which way a doubtful case falls: "a false invalidation costs one run.
//! A false survival ships an invalid corpus with a green report." Every refusal
//! here is that asymmetry read once.
//!
//! # A taxonomy-grained instance is no barrier, and the lock is why
//!
//! [`crate::Grain::Taxonomy`] reads the lock and no document. The artifact
//! carries the lock digest, and this module compares it, so a taxonomy-grained
//! verdict is decided by an ordinary comparison. The barrier is the corpus
//! grain alone, because the extent of the census is the one input the artifact
//! cannot state.

use crate::context::Date;
use crate::instance::Input;
use crate::paint::{paint, visible, ColorMode, Role};
use crate::readset::{read_back, Allowance, Expiry};
use headwater_yaml::json::Json;

/// A read set as a gate reads it back.
///
/// [`crate::ReadSet`] is what a run produces, and its rule names are the
/// `'static` names of the registry. A parsed artifact holds whatever the file
/// says, so the two types are not one type. The round trip is a test rather
/// than a hope: [`Recorded::parse`] is fed [`crate::ReadSet::render`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recorded {
    pub lock: String,
    pub clock: Date,
    pub barriers: Vec<String>,
    /// The rules whose verdict rests on the change a run was scoped to. See
    /// [`crate::readset::ReadSet::scoped`]: a change is not a corpus path, so
    /// no line here names one and no comparison over listed hashes reaches it.
    pub scoped: Vec<String>,
    pub windowed: Vec<String>,
    /// Every allowance the run read that holds through a date. An artifact of
    /// an engine before the `expires` keyword lists none, so a gate names none
    /// from it.
    pub expiries: Vec<Expiry>,
    pub versions: Vec<(String, u32)>,
    pub inputs: Vec<Input>,
}

/// A line this module cannot read, named by its number.
///
/// A gate that guessed at a malformed artifact would decide a verdict from a
/// file it did not understand, which is the failure the whole module exists to
/// refuse.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Malformed {
    pub line: usize,
    pub reason: String,
}

impl Malformed {
    pub fn render(&self) -> String {
        format!("line {}: {}", self.line, self.reason)
    }
}

impl Recorded {
    /// Read the artifact back.
    ///
    /// Every keyword is required to be one this module knows. An artifact
    /// written by a later engine with a keyword this one has never seen is
    /// refused rather than half-read, because the keyword a gate skipped is
    /// exactly where a later engine would put the next reason not to decide.
    pub fn parse(text: &str) -> Result<Self, Malformed> {
        let mut lock: Option<String> = None;
        let mut clock: Option<Date> = None;
        let mut barriers = Vec::new();
        let mut scoped = Vec::new();
        let mut windowed = Vec::new();
        let mut expiries = Vec::new();
        let mut versions = Vec::new();
        let mut inputs = Vec::new();

        for (offset, line) in text.lines().enumerate() {
            let at = offset + 1;
            let refuse = |reason: &str| Malformed {
                line: at,
                reason: reason.to_string(),
            };
            if line.trim().is_empty() {
                continue;
            }
            // An `input` line is read from both ends, because its path is the
            // one field that can hold a space: the digest, or `-`, is the last
            // field, and the path is everything between the keyword and it.
            if let Some(entry) = line.strip_prefix("input ") {
                let Some((spelled, digest)) = entry.rsplit_once(' ') else {
                    return Err(refuse("an input names no digest"));
                };
                let Some(path) = read_back(spelled) else {
                    return Err(refuse(
                        "a backslash in an input path opens no escape a read set writes",
                    ));
                };
                // `-` is the one entry that carries no hash, and the writer
                // spells it so that a reader cannot mistake it for one.
                inputs.push(match digest {
                    "-" => Input::new(path, None),
                    digest => Input::new(path, Some(digest)),
                });
                continue;
            }
            // An `expires` line has a grammar of its own, because the number
            // of its fields follows from its kind.
            if let Some(entry) = line.strip_prefix("expires ") {
                match Expiry::parse(entry) {
                    Ok(expiry) => expiries.push(expiry),
                    Err(reason) => return Err(refuse(reason)),
                }
                continue;
            }
            let fields: Vec<&str> = line.split(' ').collect();
            match fields.as_slice() {
                ["lock", digest] => lock = Some((*digest).to_string()),
                ["clock", day] => match Date::parse(day) {
                    Some(day) => clock = Some(day),
                    None => return Err(refuse("the clock is not a date of the form YYYY-MM-DD")),
                },
                ["barrier", rule] => barriers.push((*rule).to_string()),
                ["change-scoped", rule] => scoped.push((*rule).to_string()),
                ["windowed", rule] => windowed.push((*rule).to_string()),
                ["version", rule, edition] => match edition.parse::<u32>() {
                    Ok(edition) => versions.push(((*rule).to_string(), edition)),
                    Err(_) => return Err(refuse("the edition of a rule is not a whole number")),
                },
                _ => return Err(refuse("no keyword of a read set opens this line")),
            }
        }

        match (lock, clock) {
            (Some(lock), Some(clock)) => Ok(Recorded {
                lock,
                clock,
                barriers,
                scoped,
                windowed,
                expiries,
                versions,
                inputs,
            }),
            (None, _) => Err(Malformed {
                line: 0,
                reason: "the artifact states no lock, so it describes no taxonomy".to_string(),
            }),
            (_, None) => Err(Malformed {
                line: 0,
                reason: "the artifact states no clock, so it describes no day".to_string(),
            }),
        }
    }
}

/// One reason a verdict does not carry. Closed, and matched exhaustively.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reason {
    /// The taxonomy moved, so every result rests on a lock that is not there.
    LockMoved { recorded: String, found: String },
    /// A corpus-grained rule ran. See the module comment.
    Barrier { rule: String },
    /// A rule read the version a document stood at before a change, and this
    /// artifact names no change.
    ChangeScoped { rule: String },
    /// A rule read the clock, and the day the gate was asked about is not the
    /// day the run evaluated.
    DayMoved {
        rule: String,
        recorded: Date,
        asked: Date,
    },
    /// An adoption task, a suppression or an `allow:` entry holds through
    /// `until`, and that date falls between the day the run evaluated and the
    /// day the gate was asked about. The allowance is in force on one of the
    /// two days and lapsed on the other, so the findings it held are not the
    /// findings of the day asked about.
    ///
    /// Never built for [`Allowance::Waiver`]. See [`Verdict::waivers`].
    Expired {
        allowance: Allowance,
        until: Date,
        recorded: Date,
        asked: Date,
    },
    /// A listed input holds other bytes now.
    Moved {
        path: String,
        recorded: String,
        found: String,
    },
    /// A listed input is not in the tree at all.
    Gone { path: String },
    /// A listed input resolves to a location outside the repository root, so
    /// the bytes a gate would hash are not this tree's. It counts as not found
    /// whatever those bytes are: `headwater check` refuses the same path, and a
    /// gate that hashed through it would carry a verdict the run never gave.
    Escaped { path: String },
    /// A listed input carried no hash when it was read, so there is nothing to
    /// compare it against.
    Unhashed { path: String },
}

impl Reason {
    /// The name a caller branches on.
    ///
    /// Deliberately not the first words of [`Reason::render`]. That is a
    /// sentence written for a person and it is rewritten whenever the wording
    /// improves; this is a token, and a consumer of `headwater gate --json`
    /// that switched on it keeps working across such a rewrite.
    pub fn token(&self) -> &'static str {
        match self {
            Reason::LockMoved { .. } => "lock_moved",
            Reason::Barrier { .. } => "barrier",
            Reason::ChangeScoped { .. } => "change_scoped",
            Reason::DayMoved { .. } => "day_moved",
            Reason::Expired { .. } => "expiry_crossed",
            Reason::Moved { .. } => "moved",
            Reason::Gone { .. } => "gone",
            Reason::Escaped { .. } => "escaped",
            Reason::Unhashed { .. } => "unhashed",
        }
    }

    /// One reason as JSON: the token, the sentence, and the values that
    /// sentence was composed from.
    ///
    /// The values are members rather than only prose, because the whole point
    /// of the machine form is that a caller does not have to take a digest back
    /// out of a sentence. `says` is [`Reason::render`] rather than a second
    /// wording of it.
    fn json(&self) -> Json {
        let mut members: Vec<(&'static str, Json)> = vec![
            ("reason", Json::string(self.token())),
            ("says", Json::string(self.render(ColorMode::Plain))),
        ];
        let text = |value: &String| Json::string(value.clone());
        match self {
            Reason::LockMoved { recorded, found } => {
                members.extend([("recorded", text(recorded)), ("found", text(found))]);
            }
            Reason::Barrier { rule } | Reason::ChangeScoped { rule } => {
                members.push(("rule", text(rule)));
            }
            Reason::DayMoved {
                rule,
                recorded,
                asked,
            } => members.extend([
                ("rule", text(rule)),
                ("recorded", Json::string(recorded.render())),
                ("asked", Json::string(asked.render())),
            ]),
            Reason::Expired {
                allowance,
                until,
                recorded,
                asked,
            } => {
                members.push(("kind", Json::string(allowance.kind())));
                match allowance {
                    Allowance::Adoption { task } => members.push(("task", text(task))),
                    Allowance::Suppression { rule, path, line } => members.extend([
                        ("rule", text(rule)),
                        ("path", text(path)),
                        ("line", Json::Raw(line.to_string())),
                    ]),
                    Allowance::Allow { rule, between } => members.extend([
                        ("rule", text(rule)),
                        ("between", Json::Array(between.iter().map(text).collect())),
                    ]),
                    Allowance::Waiver { rule } => members.push(("rule", text(rule))),
                }
                members.extend([
                    ("until", Json::string(until.render())),
                    ("recorded", Json::string(recorded.render())),
                    ("asked", Json::string(asked.render())),
                ]);
            }
            Reason::Moved {
                path,
                recorded,
                found,
            } => members.extend([
                ("path", text(path)),
                ("recorded", text(recorded)),
                ("found", text(found)),
            ]),
            Reason::Gone { path } | Reason::Escaped { path } | Reason::Unhashed { path } => {
                members.push(("path", text(path)));
            }
        }
        Json::object(members)
    }

    pub fn render(&self, mode: ColorMode) -> String {
        match self {
            Reason::LockMoved { recorded, found } => {
                format!("the taxonomy lock reads {found} and this verdict rests on {recorded}")
            }
            Reason::Barrier { rule } => format!(
                "{rule} is a barrier: its verdict is a predicate over the extent of the census, \
                 and a list of members states no extent"
            ),
            Reason::ChangeScoped { rule } => format!(
                "{rule} read the version each document stood at before a change, and a read set \
                 lists corpus paths rather than changes"
            ),
            Reason::DayMoved {
                rule,
                recorded,
                asked,
            } => format!(
                "{rule} read the clock on {}, and this gate is asked about {}",
                recorded.render(),
                asked.render()
            ),
            Reason::Expired {
                allowance,
                until,
                recorded,
                asked,
            } => format!(
                "{} holds through {}: {}",
                named(allowance, mode),
                until.render(),
                crossing(*until, *recorded, *asked)
            ),
            Reason::Moved {
                path,
                recorded,
                found,
            } => format!(
                "{} reads {found} and this verdict rests on {recorded}",
                paint(Role::Path, &visible(path), mode)
            ),
            Reason::Gone { path } => {
                format!(
                    "{} is not in this tree",
                    paint(Role::Path, &visible(path), mode)
                )
            }
            Reason::Escaped { path } => format!(
                "{} resolves outside the repository root, so it is not read",
                paint(Role::Path, &visible(path), mode)
            ),
            Reason::Unhashed { path } => {
                format!(
                    "{} carried no hash when it was read, so nothing compares",
                    paint(Role::Path, &visible(path), mode)
                )
            }
        }
    }
}

/// An allowance as a sentence opens on it. Every name is text a repository
/// supplies, so each is written as visible text.
fn named(allowance: &Allowance, mode: ColorMode) -> String {
    match allowance {
        Allowance::Adoption { task } => format!("adoption task {}", visible(task)),
        Allowance::Suppression { rule, path, line } => format!(
            "the suppression of {} at {}:{line}",
            visible(rule),
            paint(Role::Path, &visible(path), mode)
        ),
        Allowance::Allow { rule, between } => format!(
            "the `allow` entry for {} between {} and {}",
            visible(rule),
            paint(Role::Path, &visible(&between[0]), mode),
            paint(Role::Path, &visible(&between[1]), mode)
        ),
        Allowance::Waiver { rule } => format!("the waiver of {}", visible(rule)),
    }
}

/// Which way an expiry was crossed, in words that are true of that way.
///
/// A gate can be asked about an earlier day than the run's, so "has lapsed" is
/// not always the sentence: an allowance that the run saw lapsed is in force
/// on a day at or before its date.
fn crossing(until: Date, recorded: Date, asked: Date) -> String {
    match until < asked {
        true => format!(
            "it was in force on {}, the day of the run, and it has lapsed on {}, the day this \
             gate is asked about",
            recorded.render(),
            asked.render()
        ),
        false => format!(
            "it had lapsed on {}, the day of the run, and it is in force on {}, the day this \
             gate is asked about",
            recorded.render(),
            asked.render()
        ),
    }
}

/// A conformance waiver whose date falls between the day of the run and the
/// day a gate was asked about. See [`Verdict::waivers`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waived {
    /// The conformance rule the waiver names.
    pub rule: String,
    pub until: Date,
    pub recorded: Date,
    pub asked: Date,
}

impl Waived {
    pub fn render(&self) -> String {
        format!(
            "the waiver of {} holds through {}: {}. A waiver bears on `headwater conformance \
             --level` and on no check, so it voids nothing here",
            visible(&self.rule),
            self.until.render(),
            crossing(self.until, self.recorded, self.asked)
        )
    }

    fn json(&self) -> Json {
        Json::object([
            ("rule", Json::string(self.rule.clone())),
            ("until", Json::string(self.until.render())),
            ("recorded", Json::string(self.recorded.render())),
            ("asked", Json::string(self.asked.render())),
            ("says", Json::string(self.render())),
        ])
    }
}

/// What a gate decided, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verdict {
    /// Empty exactly when the verdict carries.
    pub reasons: Vec<Reason>,
    /// The waivers whose date was crossed. Named, and never a reason.
    ///
    /// A waiver changes what `headwater conformance --level` answers and it
    /// changes no finding of `headwater check`: no reader takes a waiver
    /// against a check finding
    /// ([HW-OBL-0120](../../../../docs/obligations/0120-no-reader-takes-a-waiver-against-a-check-finding-so-one-arm-of-the-escape-partition-is-empty.md)).
    /// The verdicts a read set carries are check verdicts, so a gate that
    /// voided them over a waiver would state something false. It names the
    /// waiver instead, on a carrying verdict as well as on a voided one, and
    /// [`Verdict::carries`] does not read this list.
    ///
    /// **This reopens when HW-OBL-0120 is discharged.** Once a check finding
    /// can be waived, a waiver against a check rule holds a finding as a
    /// suppression does, and crossing its date must then void the verdict.
    pub waivers: Vec<Waived>,
    /// How many inputs the artifact listed. It is the reach of the answer, and
    /// [`Verdict::render`] prints it whichever way the answer went.
    pub listed: usize,
}

impl Verdict {
    pub fn carries(&self) -> bool {
        self.reasons.is_empty()
    }

    /// The report.
    ///
    /// The last line is printed on a carrying verdict as well as on a voided
    /// one, and it is the sentence that keeps this artifact honest. A gate that
    /// printed "the verdict carries" alone would be read as "the corpus is
    /// green", and a read set cannot say that about a corpus that gained a
    /// document.
    pub fn render(&self, mode: ColorMode) -> String {
        use std::fmt::Write;
        let mut out = String::new();
        let listed = self.listed;
        match self.carries() {
            true => {
                let _ = writeln!(
                    out,
                    "{} the verdicts this run reached about the {listed} inputs it listed carry \
                     to this tree",
                    paint(Role::Heading, "gate", mode)
                );
            }
            false => {
                let _ = writeln!(
                    out,
                    "{} the verdicts this run reached do not carry to this tree",
                    paint(Role::Heading, "gate", mode)
                );
                for reason in &self.reasons {
                    let _ = writeln!(out, "  {}", reason.render(mode));
                }
            }
        }
        for waiver in &self.waivers {
            let _ = writeln!(out, "  {}", waiver.render());
        }
        let _ = writeln!(out, "{LIMIT}");
        out
    }

    /// The verdict as JSON, in the shape `headwater gate --json` writes.
    ///
    /// # Why `limit` is a member whose value never varies
    ///
    /// [`Verdict::render`] prints [`LIMIT`] on a carrying verdict as well as on
    /// a voided one, and the doc comment above says why: a gate that printed
    /// "the verdict carries" alone would be read as "the corpus is green". A
    /// machine reader makes that mistake more easily than a person does, not
    /// less, because `"carries": true` is exactly the shape a caller wants to
    /// branch on. So the sentence is here, from the same constant the report
    /// prints, and a consumer that renders this document to a person renders
    /// the caveat with it.
    ///
    /// The destructuring below is exhaustive on purpose: a field added to
    /// [`Verdict`] and not to this document does not compile.
    pub fn render_json(&self) -> String {
        let Verdict {
            reasons,
            waivers,
            listed,
        } = self;
        Json::object([
            ("version", Json::string(VERSION)),
            ("carries", Json::Bool(self.carries())),
            ("listed", Json::Raw(listed.to_string())),
            (
                "reasons",
                Json::Array(reasons.iter().map(Reason::json).collect()),
            ),
            (
                "waivers",
                Json::Array(waivers.iter().map(Waived::json).collect()),
            ),
            ("limit", Json::string(LIMIT)),
        ])
        .render_pretty()
    }
}

/// The version of the document [`Verdict::render_json`] writes.
///
/// The document's own shape and never the engine's, which is the rule the
/// finding shape states for the same reason: a consumer outside this repository
/// holds no clone of the engine, so the bytes have to name what they are.
///
/// `1.1` added the `waivers` member and the `expiry_crossed` reason. Both are
/// additions, so a consumer of `1.0` reads a `1.1` document.
pub const VERSION: &str = "1.1";

/// The sentence that keeps this artifact honest, printed on every verdict.
///
/// One constant with two readers — [`Verdict::render`] and [`Verdict::render_json`] —
/// rather than two literals that agree until somebody edits one of them.
pub const LIMIT: &str = "this states nothing about a document this tree gained. A read set lists \
                         what a run read, and never that those were all there was";

/// Hold a published read set against the tree in front of it.
///
/// `digest_of` answers for one path in that tree, and `None` is a file that is
/// not there. The tree arrives as a function rather than as a path so that this
/// decision is testable without one, which is the same reason the clock is
/// injected into a run.
///
/// The order of the reasons is fixed: the lock, then the barriers, then the
/// clock, then the expiries, then the inputs, each in the order the artifact
/// listed them. Two runs of one gate over one tree print one report.
pub fn decide(
    recorded: &Recorded,
    lock: &str,
    asked: Date,
    digest_of: impl Fn(&str) -> Option<String>,
) -> Verdict {
    decide_within(recorded, lock, asked, |_| false, digest_of)
}

/// [`decide`], over a tree where `escapes` names each listed path that resolves
/// outside the repository root.
///
/// Such a path is [`Reason::Escaped`] and `digest_of` is never asked about it,
/// so a symlink that takes a listed path out of the tree cannot carry a verdict
/// over bytes the tree does not hold. `escapes` is asked first, for every
/// listed input, whether or not the run recorded a digest for it.
pub fn decide_within(
    recorded: &Recorded,
    lock: &str,
    asked: Date,
    escapes: impl Fn(&str) -> bool,
    digest_of: impl Fn(&str) -> Option<String>,
) -> Verdict {
    let mut reasons = Vec::new();

    if recorded.lock != lock {
        reasons.push(Reason::LockMoved {
            recorded: recorded.lock.clone(),
            found: lock.to_string(),
        });
    }

    for rule in &recorded.barriers {
        reasons.push(Reason::Barrier { rule: rule.clone() });
    }

    // Unconditional, as a barrier is, and for a reason of the same shape. A day
    // moved or it did not, and a gate is told which. A change is named nowhere
    // in this artifact, so there is no comparison to make and the verdict of
    // such a rule never carries.
    for rule in &recorded.scoped {
        reasons.push(Reason::ChangeScoped { rule: rule.clone() });
    }

    if asked != recorded.clock {
        for rule in &recorded.windowed {
            reasons.push(Reason::DayMoved {
                rule: rule.clone(),
                recorded: recorded.clock,
                asked,
            });
        }
    }

    // An allowance is named when its state differs between the two days, in
    // either direction. `until` is the last day it holds, so on that day the
    // state is the state of every day before it. One that had lapsed before
    // the run is lapsed on every later day too, and no later day is a reason.
    let mut waivers = Vec::new();
    for expiry in &recorded.expiries {
        if expiry.lapsed(recorded.clock) == expiry.lapsed(asked) {
            continue;
        }
        match &expiry.allowance {
            // Named and not a reason. See [`Verdict::waivers`] for why, and
            // for the condition that turns this arm into a reason.
            Allowance::Waiver { rule } => waivers.push(Waived {
                rule: rule.clone(),
                until: expiry.until,
                recorded: recorded.clock,
                asked,
            }),
            allowance => reasons.push(Reason::Expired {
                allowance: allowance.clone(),
                until: expiry.until,
                recorded: recorded.clock,
                asked,
            }),
        }
    }

    for input in &recorded.inputs {
        if escapes(&input.path) {
            reasons.push(Reason::Escaped {
                path: input.path.clone(),
            });
            continue;
        }
        match (&input.digest, digest_of(&input.path)) {
            (None, _) => reasons.push(Reason::Unhashed {
                path: input.path.clone(),
            }),
            (Some(_), None) => reasons.push(Reason::Gone {
                path: input.path.clone(),
            }),
            (Some(recorded), Some(found)) if *recorded != found => reasons.push(Reason::Moved {
                path: input.path.clone(),
                recorded: recorded.clone(),
                found,
            }),
            (Some(_), Some(_)) => {}
        }
    }

    Verdict {
        reasons,
        waivers,
        listed: recorded.inputs.len(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instance::{Instance, Outcome};
    use crate::readset::{ReadSet, Rule};
    use crate::scope::Grain;

    fn day(text: &str) -> Date {
        Date::parse(text).expect("a date")
    }

    fn recorded(text: &str) -> Recorded {
        Recorded::parse(text).expect("an artifact this module wrote")
    }

    /// One document, one hash, no barrier and no windowed rule.
    fn plain() -> Recorded {
        recorded("lock sha256:lock\nclock 2026-08-13\nversion a.rule 1\ninput docs/a.md sha256:a\n")
    }

    fn tree<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        move |path: &str| {
            pairs
                .iter()
                .find(|(known, _)| *known == path)
                .map(|(_, digest)| (*digest).to_string())
        }
    }

    /// The writer and the reader agree, and this is the test that says so.
    #[test]
    fn what_a_run_renders_is_what_a_gate_parses() {
        let set = ReadSet::of(
            "sha256:lock",
            day("2026-08-13"),
            &[
                Rule {
                    name: "wide.rule",
                    version: 2,
                    needs_clock: false,
                    needs_prior: false,
                },
                Rule {
                    name: "dated.rule",
                    version: 1,
                    needs_clock: true,
                    needs_prior: false,
                },
            ],
            &[
                Instance::of(
                    "wide.rule",
                    Grain::Corpus,
                    vec![Input::new("docs/a.md", Some("sha256:a"))],
                    Outcome::Passed,
                ),
                Instance::of(
                    "dated.rule",
                    Grain::Document,
                    vec![Input::new("docs/b.md", None)],
                    Outcome::Passed,
                ),
            ],
        );
        let read = Recorded::parse(&set.render()).expect("the artifact this run wrote");
        assert_eq!(read.lock, "sha256:lock");
        assert_eq!(read.clock, day("2026-08-13"));
        assert_eq!(read.barriers, vec!["wide.rule".to_string()]);
        assert_eq!(read.windowed, vec!["dated.rule".to_string()]);
        assert_eq!(
            read.versions,
            vec![("wide.rule".to_string(), 2), ("dated.rule".to_string(), 1)]
        );
        assert_eq!(
            read.inputs,
            vec![
                Input::new("docs/a.md", Some("sha256:a")),
                Input::new("docs/b.md", None),
            ]
        );
    }

    /// Every listed hash stands, so the verdict carries — and the report still
    /// states what it does not cover.
    #[test]
    fn an_unchanged_tree_carries_the_verdict() {
        let verdict = decide(
            &plain(),
            "sha256:lock",
            day("2026-08-13"),
            tree(&[("docs/a.md", "sha256:a")]),
        );
        assert!(verdict.carries());
        assert!(verdict
            .render(ColorMode::Plain)
            .contains("carry to this tree"));
        assert!(verdict
            .render(ColorMode::Plain)
            .contains("nothing about a document this tree gained"));
    }

    /// A listed input that holds other bytes voids the verdict, and the report
    /// names the file.
    #[test]
    fn a_moved_hash_voids_the_verdict() {
        let verdict = decide(
            &plain(),
            "sha256:lock",
            day("2026-08-13"),
            tree(&[("docs/a.md", "sha256:other")]),
        );
        assert!(!verdict.carries());
        assert_eq!(
            verdict.reasons,
            vec![Reason::Moved {
                path: "docs/a.md".to_string(),
                recorded: "sha256:a".to_string(),
                found: "sha256:other".to_string(),
            }]
        );
    }

    /// A listed input that is not in the tree voids the verdict too, and it is
    /// a different reason from a hash that moved.
    #[test]
    fn a_deleted_input_voids_the_verdict() {
        let verdict = decide(&plain(), "sha256:lock", day("2026-08-13"), tree(&[]));
        assert_eq!(
            verdict.reasons,
            vec![Reason::Gone {
                path: "docs/a.md".to_string()
            }]
        );
    }

    /// A listed input that resolves outside the root voids the verdict even
    /// where the bytes it reaches hash to the recorded digest, and the tree is
    /// never asked for them.
    #[test]
    fn an_input_that_escapes_the_root_voids_the_verdict_unread() {
        let verdict = decide_within(
            &plain(),
            "sha256:lock",
            day("2026-08-13"),
            |path| path == "docs/a.md",
            |_| panic!("an escaped path is never read"),
        );
        assert!(!verdict.carries());
        assert_eq!(
            verdict.reasons,
            vec![Reason::Escaped {
                path: "docs/a.md".to_string()
            }]
        );
        assert_eq!(verdict.reasons[0].token(), "escaped");
        assert_eq!(
            verdict.reasons[0].render(ColorMode::Plain),
            "docs/a.md resolves outside the repository root, so it is not read"
        );
        let carried = decide_within(
            &plain(),
            "sha256:lock",
            day("2026-08-13"),
            |_| false,
            tree(&[("docs/a.md", "sha256:a")]),
        );
        assert!(carried.carries(), "{carried:?}");
    }

    /// A lock that moved voids every result at once, because the lock digest is
    /// a component of every cache key.
    #[test]
    fn a_moved_lock_voids_the_verdict() {
        let verdict = decide(
            &plain(),
            "sha256:other",
            day("2026-08-13"),
            tree(&[("docs/a.md", "sha256:a")]),
        );
        assert!(!verdict.carries());
        assert!(matches!(verdict.reasons[0], Reason::LockMoved { .. }));
    }

    /// This is the construction the issue names. The artifact lists one
    /// document, that document is untouched, and the corpus-grained verdict
    /// still does not carry — because a merge that added a second claimant
    /// moves no listed hash.
    #[test]
    fn a_barrier_never_carries_even_when_every_listed_hash_stands() {
        let held = recorded(
            "lock sha256:lock\nclock 2026-08-13\nbarrier identifier.claimed_twice\n\
             version identifier.claimed_twice 1\ninput docs/a.md sha256:a\n",
        );
        let verdict = decide(
            &held,
            "sha256:lock",
            day("2026-08-13"),
            tree(&[("docs/a.md", "sha256:a")]),
        );
        assert!(!verdict.carries());
        assert_eq!(
            verdict.reasons,
            vec![Reason::Barrier {
                rule: "identifier.claimed_twice".to_string()
            }]
        );
        assert!(verdict
            .render(ColorMode::Plain)
            .contains("a list of members states no extent"));
    }

    /// The clock is the second thing that voids a verdict with no tree change
    /// at all, and it reaches the rules that read it.
    #[test]
    fn a_later_day_voids_a_windowed_rule() {
        let held = recorded(
            "lock sha256:lock\nclock 2026-08-13\nwindowed relation.participation.overdue\n\
             version relation.participation.overdue 1\ninput docs/a.md sha256:a\n",
        );
        let standing = tree(&[("docs/a.md", "sha256:a")]);
        assert!(decide(&held, "sha256:lock", day("2026-08-13"), &standing).carries());
        let later = decide(&held, "sha256:lock", day("2026-09-13"), &standing);
        assert_eq!(
            later.reasons,
            vec![Reason::DayMoved {
                rule: "relation.participation.overdue".to_string(),
                recorded: day("2026-08-13"),
                asked: day("2026-09-13"),
            }]
        );
    }

    /// A run with no windowed rule is about a tree alone, so the day moving
    /// decides nothing.
    #[test]
    fn a_later_day_carries_a_run_that_read_no_clock() {
        let verdict = decide(
            &plain(),
            "sha256:lock",
            day("2027-01-01"),
            tree(&[("docs/a.md", "sha256:a")]),
        );
        assert!(verdict.carries());
    }

    /// An input the walk never hashed stops the gate deciding, which is what
    /// the read set publishes it for.
    #[test]
    fn an_input_with_no_hash_stops_the_gate() {
        let held = recorded("lock sha256:lock\nclock 2026-08-13\ninput docs/a.md -\n");
        let verdict = decide(
            &held,
            "sha256:lock",
            day("2026-08-13"),
            tree(&[("docs/a.md", "sha256:a")]),
        );
        assert_eq!(
            verdict.reasons,
            vec![Reason::Unhashed {
                path: "docs/a.md".to_string()
            }]
        );
    }

    /// A keyword this module does not know is refused rather than skipped.
    #[test]
    fn an_unknown_keyword_is_refused() {
        let refusal = Recorded::parse("lock sha256:l\nclock 2026-08-13\nrumour docs/a.md\n")
            .expect_err("a line no keyword opens");
        assert_eq!(refusal.line, 3);
        assert!(refusal.render().contains("no keyword of a read set"));
    }

    /// An artifact with no lock describes no taxonomy, so no verdict can rest
    /// on it.
    #[test]
    fn an_artifact_with_no_lock_is_refused() {
        let refusal = Recorded::parse("clock 2026-08-13\n").expect_err("no lock");
        assert!(refusal.render().contains("states no lock"));
    }

    /// A change-scoped verdict never carries, whatever the listed hashes did.
    ///
    /// The barrier's rule, one input further out. A barrier rests on the extent
    /// of the census and a list of members states no extent. This rests on the
    /// change a run was scoped to, and a list of corpus paths names no change.
    /// The tree below is the tree the run read, hash for hash, which is what
    /// makes the refusal a property of the input rather than of the bytes.
    #[test]
    fn a_change_scoped_verdict_never_carries_even_when_every_listed_hash_stands() {
        let held = recorded(
            "lock sha256:lock\nclock 2026-08-13\nchange-scoped warrant.promoted\n\
             version warrant.promoted 1\ninput docs/a.md sha256:a\n",
        );
        assert_eq!(held.scoped, vec!["warrant.promoted".to_string()]);

        let verdict = decide(
            &held,
            "sha256:lock",
            day("2026-08-13"),
            tree(&[("docs/a.md", "sha256:a")]),
        );
        assert!(!verdict.carries(), "{:?}", verdict.reasons);
        assert!(matches!(
            verdict.reasons.first(),
            Some(Reason::ChangeScoped { .. })
        ));
        assert!(verdict
            .render(ColorMode::Plain)
            .contains("lists corpus paths rather than changes"));
    }

    /// The palette a gate report reaches, in the shape
    /// [`headwater_check::paint::tests`] and `route.rs`'s own case table
    /// already use: a substring per role, checked under [`ColorMode::Ansi`].
    #[test]
    fn each_line_reaches_the_role_the_palette_gives_it() {
        struct Case {
            what: &'static str,
            opens_with: &'static str,
        }
        let cases = [
            Case {
                what: "the report opens on a heading, bold in the default color",
                opens_with: "\u{1b}[1mgate\u{1b}[0m the verdicts",
            },
            Case {
                what: "a moved path is a path, cyan",
                opens_with: "\u{1b}[36mdocs/a.md\u{1b}[0m reads",
            },
        ];
        let carrying = decide(
            &plain(),
            "sha256:lock",
            day("2026-08-13"),
            tree(&[("docs/a.md", "sha256:a")]),
        );
        let moved = decide(
            &plain(),
            "sha256:lock",
            day("2026-08-13"),
            tree(&[("docs/a.md", "sha256:different")]),
        );
        let painted = format!(
            "{}{}",
            carrying.render(ColorMode::Ansi),
            moved.render(ColorMode::Ansi)
        );
        for case in cases {
            assert!(
                painted.contains(case.opens_with),
                "{}: no `{}` in\n{painted}",
                case.what,
                case.opens_with.escape_debug()
            );
        }
    }

    /// `Plain` writes not one escape byte, on the promise every recorded
    /// fixture and every machine reader of a gate report depends on.
    #[test]
    fn plain_mode_writes_no_escape_sequence() {
        let verdict = decide(
            &plain(),
            "sha256:lock",
            day("2026-08-13"),
            tree(&[("docs/a.md", "sha256:different")]),
        );
        assert!(!verdict.render(ColorMode::Plain).contains('\x1b'));
    }

    /// The inputs of the #2070 cases: a space, a control character, a literal
    /// backslash-n, a line feed, a leading and trailing space, and a backslash
    /// before a hex form. Then the right-to-left override of #2442, and the
    /// literal text of its escape.
    fn hostile_inputs() -> Vec<Input> {
        vec![
            Input::new("docs/a b.md", Some("sha256:space")),
            Input::new("docs/a\u{7}b.md", Some("sha256:bell")),
            Input::new("docs/a\\nb.md", Some("sha256:backslash")),
            Input::new("docs/a\nb.md", Some("sha256:feed")),
            Input::new("docs/ trailing .md", None),
            Input::new("docs/a\\x07b.md", Some("sha256:hex")),
            Input::new("::docs/a.md", Some("sha256:command")),
            Input::new("docs/a\u{202e}b.md", Some("sha256:override")),
            Input::new("docs/a\\u{202e}b.md", Some("sha256:spelled")),
        ]
    }

    fn hostile_set() -> ReadSet {
        ReadSet::of(
            "sha256:lock",
            day("2026-08-13"),
            &[Rule {
                name: "a.rule",
                version: 1,
                needs_clock: false,
                needs_prior: false,
            }],
            &[Instance::of(
                "a.rule",
                Grain::Document,
                hostile_inputs(),
                Outcome::Passed,
            )],
        )
    }

    /// A path is read back exactly, whatever characters it holds (#2070). A
    /// space no longer adds a field, and a control character and a literal
    /// backslash no longer read back as one string.
    #[test]
    fn every_input_path_reads_back_exactly() {
        let text = hostile_set().render();
        let read = Recorded::parse(&text).expect("the artifact this run wrote");
        // The read set writes its inputs in path order.
        let mut given = hostile_inputs();
        given.sort_by(|a, b| a.path.cmp(&b.path));
        let mut inputs = read.inputs.clone();
        inputs.sort_by(|a, b| a.path.cmp(&b.path));
        assert_eq!(inputs, given, "{text}");
        for line in text.lines() {
            assert!(
                !line.contains(['\u{7}', '\u{202e}']),
                "a control character reached the artifact: {line:?}"
            );
        }
    }

    /// With the paths read back raw, the tree is asked about the file itself,
    /// so an unchanged tree carries and one moved byte names the file.
    #[test]
    fn a_hostile_path_carries_and_moves_like_any_other() {
        let read = Recorded::parse(&hostile_set().render()).expect("the artifact this run wrote");
        let mut known: Vec<(String, String)> = hostile_inputs()
            .into_iter()
            .filter_map(|input| input.digest.map(|digest| (input.path, digest)))
            .collect();
        let lookup = |known: &[(String, String)], path: &str| {
            known
                .iter()
                .find(|(listed, _)| listed == path)
                .map(|(_, digest)| digest.clone())
        };
        // The one input with no digest stops the verdict, so drop it.
        let mut carried = read.clone();
        carried.inputs.retain(|input| input.digest.is_some());
        let verdict = decide(&carried, "sha256:lock", day("2026-08-13"), |path| {
            lookup(&known, path)
        });
        assert!(verdict.carries(), "{verdict:?}");

        known[1].1 = "sha256:other".to_string();
        let verdict = decide(&carried, "sha256:lock", day("2026-08-13"), |path| {
            lookup(&known, path)
        });
        assert_eq!(
            verdict.reasons,
            vec![Reason::Moved {
                path: "docs/a\u{7}b.md".to_string(),
                recorded: "sha256:bell".to_string(),
                found: "sha256:other".to_string(),
            }]
        );
        let said = verdict.reasons[0].render(ColorMode::Plain);
        assert!(said.starts_with("docs/a\\x07b.md reads"), "{said}");
        assert!(!said.contains('\u{7}'), "{said:?}");
    }

    /// A malformed escape refuses the line rather than guessing at a path.
    #[test]
    fn a_malformed_escape_in_a_path_refuses_the_line() {
        for path in [
            "docs/a\\q.md",
            "docs/a\\x0.md",
            "docs/a\\xzz.md",
            "docs/a\\",
            "docs/a\\u202e.md",
            "docs/a\\u202e}.md",
            "docs/a\\u{}.md",
            "docs/a\\u{202e.md",
            "docs/a\\u{202e",
            "docs/a\\u{20 2e}.md",
            "docs/a\\u{+202e}.md",
            "docs/a\\u{d800}.md",
            "docs/a\\u{110000}.md",
            "docs/a\\u{000202e}.md",
            "docs/a\\u{10000202e}.md",
        ] {
            let text = format!("lock sha256:lock\nclock 2026-08-13\ninput {path} sha256:a\n");
            let refused = Recorded::parse(&text).expect_err(path);
            assert_eq!(refused.line, 3, "{path}");
        }
    }

    // ── Expiries (#2437) ────────────────────────────────────────────────────

    const D: &str = "2027-03-18";
    const NEXT: &str = "2027-03-19";

    /// [`plain`] with one `expires` line: every listed hash stands and no rule
    /// read the clock, so an expiry is the one thing that can void it.
    fn expiring(line: &str) -> Recorded {
        recorded(&format!(
            "lock sha256:lock\nclock 2027-01-01\n{line}\nversion a.rule 1\ninput docs/a.md \
             sha256:a\n"
        ))
    }

    fn asked_on(held: &Recorded, asked: &str) -> Verdict {
        decide(
            held,
            "sha256:lock",
            day(asked),
            tree(&[("docs/a.md", "sha256:a")]),
        )
    }

    /// The contract's own table. An expiry holds through its last day, so the
    /// verdict carries on that day and voids on the next, and the reason names
    /// the kind, the allowance and the date.
    #[test]
    fn each_voiding_allowance_carries_on_its_last_day_and_voids_on_the_next() {
        let cases = [
            (
                "expires adoption 2027-03-18 AD-3",
                Allowance::Adoption {
                    task: "AD-3".to_string(),
                },
                "adoption",
                "adoption task AD-3 holds through 2027-03-18",
            ),
            (
                "expires suppression 2027-03-18 link.broken docs/a.md:7",
                Allowance::Suppression {
                    rule: "link.broken".to_string(),
                    path: "docs/a.md".to_string(),
                    line: 7,
                },
                "suppression",
                "the suppression of link.broken at docs/a.md:7 holds through 2027-03-18",
            ),
            (
                "expires allow 2027-03-18 identifier.claimed_twice docs vendor/docs",
                Allowance::Allow {
                    rule: "identifier.claimed_twice".to_string(),
                    between: ["docs".to_string(), "vendor/docs".to_string()],
                },
                "allow",
                "the `allow` entry for identifier.claimed_twice between docs and vendor/docs \
                 holds through 2027-03-18",
            ),
        ];
        for (line, allowance, kind, opens) in cases {
            let held = expiring(line);
            assert_eq!(
                held.expiries,
                vec![Expiry {
                    until: day(D),
                    allowance: allowance.clone()
                }],
                "{line}"
            );
            let on = asked_on(&held, D);
            assert!(on.carries(), "{line}: {:?}", on.reasons);
            let after = asked_on(&held, NEXT);
            assert!(!after.carries(), "{line}");
            assert_eq!(
                after.reasons,
                vec![Reason::Expired {
                    allowance,
                    until: day(D),
                    recorded: day("2027-01-01"),
                    asked: day(NEXT),
                }],
                "{line}"
            );
            assert_eq!(after.reasons[0].token(), "expiry_crossed");
            let said = after.reasons[0].render(ColorMode::Plain);
            assert!(said.starts_with(opens), "{said}");
            assert!(
                said.ends_with(
                    "it was in force on 2027-01-01, the day of the run, and it has lapsed on \
                     2027-03-19, the day this gate is asked about"
                ),
                "{said}"
            );
            let json = after.render_json();
            assert!(json.contains("\"reason\": \"expiry_crossed\""), "{json}");
            assert!(json.contains(&format!("\"kind\": \"{kind}\"")), "{json}");
            assert!(json.contains("\"until\": \"2027-03-18\""), "{json}");
            assert!(json.contains("\"recorded\": \"2027-01-01\""), "{json}");
            assert!(json.contains("\"asked\": \"2027-03-19\""), "{json}");
            assert!(after.waivers.is_empty());
        }
    }

    /// What each kind names in the JSON, as members and never only as prose.
    #[test]
    fn the_json_of_an_expiry_names_what_it_is_in_members() {
        let held = recorded(
            "lock sha256:lock\nclock 2027-01-01\nexpires adoption 2027-03-18 AD-3\n\
             expires suppression 2027-03-18 link.broken docs/a.md:7\n\
             expires allow 2027-03-18 identifier.claimed_twice docs vendor/docs\n",
        );
        let json = asked_on(&held, NEXT).render_json();
        for member in [
            "\"version\": \"1.1\"",
            "\"task\": \"AD-3\"",
            "\"rule\": \"link.broken\"",
            "\"path\": \"docs/a.md\"",
            "\"line\": 7",
            "\"rule\": \"identifier.claimed_twice\"",
            "\"between\": [",
            "\"vendor/docs\"",
            "\"waivers\": []",
        ] {
            assert!(json.contains(member), "{member} in {json}");
        }
    }

    /// A waiver changes no check verdict, so a gate names one that crossed its
    /// date and voids nothing over it: the verdict carries, the exit status a
    /// caller reads from `carries` does not move, and the waiver is still in
    /// the report and in the JSON.
    #[test]
    fn a_waiver_that_lapsed_is_named_and_the_verdict_still_carries() {
        let held = expiring("expires waiver 2027-03-18 structure.section.missing");
        assert_eq!(
            held.expiries,
            vec![Expiry {
                until: day(D),
                allowance: Allowance::Waiver {
                    rule: "structure.section.missing".to_string()
                },
            }]
        );
        let on = asked_on(&held, D);
        assert!(on.carries() && on.waivers.is_empty(), "{on:?}");
        assert!(!on.render(ColorMode::Plain).contains("waiver"));

        let after = asked_on(&held, NEXT);
        assert!(after.carries(), "{:?}", after.reasons);
        assert!(after.reasons.is_empty());
        assert_eq!(
            after.waivers,
            vec![Waived {
                rule: "structure.section.missing".to_string(),
                until: day(D),
                recorded: day("2027-01-01"),
                asked: day(NEXT),
            }]
        );
        let said = after.render(ColorMode::Plain);
        assert!(said.contains("carry to this tree"), "{said}");
        assert!(
            said.contains(
                "  the waiver of structure.section.missing holds through 2027-03-18: it was in \
                 force on 2027-01-01, the day of the run, and it has lapsed on 2027-03-19, the \
                 day this gate is asked about. A waiver bears on `headwater conformance --level` \
                 and on no check, so it voids nothing here\n"
            ),
            "{said}"
        );
        let json = after.render_json();
        assert!(json.contains("\"carries\": true"), "{json}");
        assert!(json.contains("\"reasons\": []"), "{json}");
        assert!(json.contains("\"waivers\": [\n"), "{json}");
        assert!(
            json.contains("\"rule\": \"structure.section.missing\""),
            "{json}"
        );
        assert!(json.contains("\"until\": \"2027-03-18\""), "{json}");
    }

    /// A waiver is printed on a voided verdict as well, after the reasons.
    #[test]
    fn a_lapsed_waiver_is_printed_on_a_voided_verdict_too() {
        let held = recorded(
            "lock sha256:lock\nclock 2027-01-01\nexpires adoption 2027-03-18 AD-3\n\
             expires waiver 2027-03-18 structure.section.missing\ninput docs/a.md sha256:a\n",
        );
        let after = asked_on(&held, NEXT);
        assert!(!after.carries());
        assert_eq!(after.reasons.len(), 1);
        assert_eq!(after.waivers.len(), 1);
        let said = after.render(ColorMode::Plain);
        let task = said.find("adoption task AD-3").expect("the task");
        let waiver = said.find("the waiver of").expect("the waiver");
        let limit = said.find(LIMIT).expect("the limit");
        assert!(task < waiver && waiver < limit, "{said}");
    }

    /// An allowance that had lapsed before the run is in the same state on
    /// every later day, so no later day is a reason.
    #[test]
    fn an_allowance_that_lapsed_before_the_run_is_not_named_on_a_later_day() {
        let held = recorded(
            "lock sha256:lock\nclock 2027-01-01\nexpires adoption 2026-12-31 AD-1\n\
             expires waiver 2026-12-31 structure.section.missing\ninput docs/a.md sha256:a\n",
        );
        let later = asked_on(&held, "2027-06-01");
        assert!(later.carries(), "{:?}", later.reasons);
        assert!(later.waivers.is_empty());
        let same = asked_on(&held, "2027-01-01");
        assert!(same.carries() && same.waivers.is_empty());
    }

    /// The crossing voids in both directions, as a windowed rule does. The run
    /// saw the task lapsed, and on the earlier day it was in force, so the
    /// sentence states that and never that it "has lapsed".
    #[test]
    fn an_earlier_day_on_which_a_lapsed_allowance_was_in_force_voids_the_verdict() {
        let held = recorded(
            "lock sha256:lock\nclock 2027-01-01\nexpires adoption 2026-12-31 AD-1\n\
             expires waiver 2026-12-31 structure.section.missing\ninput docs/a.md sha256:a\n",
        );
        // The last day it held, which is the boundary from the other side.
        let earlier = asked_on(&held, "2026-12-31");
        assert_eq!(
            earlier.reasons,
            vec![Reason::Expired {
                allowance: Allowance::Adoption {
                    task: "AD-1".to_string()
                },
                until: day("2026-12-31"),
                recorded: day("2027-01-01"),
                asked: day("2026-12-31"),
            }]
        );
        let said = earlier.reasons[0].render(ColorMode::Plain);
        assert_eq!(
            said,
            "adoption task AD-1 holds through 2026-12-31: it had lapsed on 2027-01-01, the day \
             of the run, and it is in force on 2026-12-31, the day this gate is asked about"
        );
        assert_eq!(earlier.waivers.len(), 1);
        assert!(
            earlier.render(ColorMode::Plain).contains(
                "the waiver of structure.section.missing holds through 2026-12-31: it had lapsed \
                 on 2027-01-01, the day of the run, and it is in force on 2026-12-31"
            ),
            "{}",
            earlier.render(ColorMode::Plain)
        );
    }

    /// The fixed order: the lock, the barriers, the clock, the expiries, the
    /// inputs.
    #[test]
    fn an_expiry_is_reported_after_the_clock_and_before_the_inputs() {
        let held = recorded(
            "lock sha256:lock\nclock 2027-01-01\nbarrier wide.rule\nwindowed dated.rule\n\
             expires adoption 2027-03-18 AD-3\ninput docs/a.md sha256:a\n",
        );
        let verdict = decide(&held, "sha256:lock", day(NEXT), tree(&[]));
        let tokens: Vec<&str> = verdict.reasons.iter().map(Reason::token).collect();
        assert_eq!(tokens, ["barrier", "day_moved", "expiry_crossed", "gone"]);
    }

    /// The writer and the reader agree on every kind, whatever the free text
    /// holds: a task identifier is a YAML scalar and a path is a file name.
    #[test]
    fn hostile_names_in_an_expiry_read_back_exactly() {
        let hostile = [
            "AD 3",
            " lead and trail ",
            "a\nb",
            "a\\nb",
            "a\\x20b",
            "back\\slash",
            "tab\there",
            "\u{1b}[31mred",
            "::error ::x",
            "docs/a b.md:9",
            "caf\u{e9}",
            "a\u{202e}b",
            "a\\u{202e}b",
            "",
        ];
        let mut set = ReadSet::of("sha256:lock", day("2027-01-01"), &[], &[]);
        for (at, name) in hostile.iter().enumerate() {
            let name = (*name).to_string();
            let line = u32::try_from(at).expect("a small number") + 1;
            set.expiries.extend([
                Expiry {
                    until: day(D),
                    allowance: Allowance::Adoption { task: name.clone() },
                },
                Expiry {
                    until: day(D),
                    allowance: Allowance::Suppression {
                        rule: "link.broken".to_string(),
                        path: name.clone(),
                        line: line as usize,
                    },
                },
                Expiry {
                    until: day(D),
                    allowance: Allowance::Allow {
                        rule: "identifier.claimed_twice".to_string(),
                        between: [name.clone(), format!("{name} b")],
                    },
                },
                Expiry {
                    until: day(D),
                    allowance: Allowance::Waiver { rule: name },
                },
            ]);
        }
        let text = set.render();
        assert_eq!(
            text.lines().count(),
            2 + hostile.len() * 4,
            "one line for each expiry, whatever it holds:\n{text}"
        );
        assert!(!text.contains(['\u{1b}', '\t', '\u{202e}']), "{text:?}");
        let read = Recorded::parse(&text).expect("the artifact this run wrote");
        assert_eq!(read.expiries, set.expiries);
    }

    /// Where the lines go in the artifact: after the other lines that decide
    /// the answer with no hash, and before the versions and the inputs.
    #[test]
    fn the_expires_lines_are_written_above_the_versions() {
        let mut set = ReadSet::of(
            "sha256:lock",
            day("2027-01-01"),
            &[Rule {
                name: "dated.rule",
                version: 1,
                needs_clock: true,
                needs_prior: false,
            }],
            &[Instance::of(
                "dated.rule",
                Grain::Document,
                vec![Input::new("docs/a.md", Some("sha256:a"))],
                Outcome::Passed,
            )],
        );
        assert!(set.expiries.is_empty(), "no instance carries an expiry");
        set.expiries.push(Expiry {
            until: day(D),
            allowance: Allowance::Adoption {
                task: "AD-3".to_string(),
            },
        });
        assert_eq!(
            set.render(),
            "lock sha256:lock\nclock 2027-01-01\nwindowed dated.rule\n\
             expires adoption 2027-03-18 AD-3\nversion dated.rule 1\n\
             input docs/a.md sha256:a\n"
        );
    }

    /// A malformed kind, date, line number or escape refuses the line by its
    /// number, and so does a line with a field too few or one too many.
    #[test]
    fn a_malformed_expiry_refuses_the_line() {
        for (line, why) in [
            ("expires rumour 2027-03-18 AD-3", "no such kind"),
            ("expires adoption 2027-3-18 AD-3", "date"),
            ("expires adoption someday AD-3", "date"),
            ("expires adoption 2027-03-18", "names"),
            ("expires adoption", "names"),
            ("expires adoption 2027-03-18 AD 3", "names"),
            ("expires adoption 2027-03-18 AD\\q", "escape"),
            ("expires waiver 2027-03-18 a.rule extra", "names"),
            (
                "expires suppression 2027-03-18 link.broken docs/a.md",
                "line",
            ),
            (
                "expires suppression 2027-03-18 link.broken docs/a.md:x",
                "line",
            ),
            ("expires suppression 2027-03-18 link.broken", "names"),
            (
                "expires suppression 2027-03-18 link.broken docs/a\\q.md:7",
                "escape",
            ),
            ("expires allow 2027-03-18 a.rule docs", "names"),
            ("expires allow 2027-03-18 a.rule docs vendor more", "names"),
            ("expires allow 2027-03-18 a.rule docs ven\\qdor", "escape"),
        ] {
            let text = format!("lock sha256:lock\nclock 2027-01-01\n{line}\n");
            let refused = Recorded::parse(&text).expect_err(line);
            assert_eq!(refused.line, 3, "{line}");
            assert!(refused.reason.contains(why), "{line}: {}", refused.reason);
        }
    }

    /// An artifact of an engine before this keyword lists no expiry, so the
    /// gate names none from it and decides as it did.
    #[test]
    fn an_artifact_with_no_expires_line_reads_as_no_expiry() {
        assert!(plain().expiries.is_empty());
        let verdict = asked_on(&plain(), "2030-01-01");
        assert!(verdict.carries() && verdict.waivers.is_empty());
        assert!(verdict.render_json().contains("\"waivers\": []"));
    }
}
