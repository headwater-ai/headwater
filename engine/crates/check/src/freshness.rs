// SPDX-License-Identifier: Apache-2.0
//! Two Shape-origin checks that read a declared date against the date of the
//! run (#2382).
//!
//! `freshness.window.exceeded` reports a document whose freshness date is
//! further back than the taxonomy allows. `facet.date.future` reports a date
//! facet that states a day after the run. Until they existed, a document last
//! verified in 2020 under a window of 30 days passed a strict run, and so did
//! one dated 2031. [Authoring and
//! lifecycle](../../../../docs/spec/authoring-and-lifecycle.md#freshness-and-staleness)
//! claimed both reports and no code gave either one.
//!
//! # Both are opt-in, and the package already ships the window
//!
//! `headwater/standard` declares `stale_after_days: 180`, so a rule that ran
//! wherever a window stands would give every adopter new findings on an engine
//! upgrade. Both rules are in [`crate::OPT_IN`] for that reason, and a control
//! of the lock is what turns one on.
//! [HW-DR-0161](../../../../docs/decisions/0161-a-check-takes-the-date-from-the-run-and-time-alone-fails-a-strict-run-only-where-the-team-asked.md)
//! is the ruling, and it holds the contract of every rule that reads the date.
//!
//! # What the window rule declines, and why each one is not a finding
//!
//! A document at a `terminal-` state passes. It is kept as a record, nobody
//! verifies it again, and a finding there could clear only by a date that is
//! false. An `asserted` document is a skip with a reason, because [authoring
//! and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md#the-warrant-and-what-each-value-requires)
//! says the engine never reports one as stale. HW-OBL-0126 holds the open
//! question of what its date means. A date that is absent or that no calendar
//! holds is a skip too: `facet.required.missing` and `facet.value.not_of_type`
//! own those defects.
//!
//! # What the future rule reads
//!
//! Every facet in a role that says when something already happened:
//! `freshness`, `state_entered` and `created`. A `status_since` in 2031 is
//! worse than a wrong date on a page, because it holds every participation
//! window of the document shut, and
//! [`crate::participation`] reads it as "owes nothing yet". It reads the facet
//! whatever the warrant and the state, because a date that has not arrived is
//! wrong on every document.
//!
//! # Why neither offers a fix
//!
//! The correct date is when a person did something. An engine that wrote one
//! would forge the assertion that the date is.

use crate::context::Date;
use crate::finding::{at, Finding, Severity};
use crate::instance::Outcome;
use crate::lifecycle_state::{Standing, StateFacet, Stood};
use crate::scope::{DocumentCheck, DocumentView, ExportTargets};
use crate::shape::Shape;
use headwater_doc::{ASSERTED, WARRANT};
use headwater_yaml::{Entry, Mapping};

/// A freshness date further back than its declared window.
pub const WINDOW: &str = "freshness.window.exceeded";

/// A date that states when something happened, and that is after the run.
pub const FUTURE: &str = "facet.date.future";

/// How many days past the date of the run a date may stand before it is in the
/// future.
///
/// The date of the run is the UTC day, and a person writes the local one. No
/// zone is more than 14 hours ahead of UTC, so the local date is at most one
/// day ahead.
const ZONE_ALLOWANCE: i64 = 1;

/// The role of the facet that the window is declared on.
const FRESHNESS: &str = "freshness";

/// The roles whose value is the date of something that already happened.
const PAST: [&str; 3] = [FRESHNESS, "state_entered", "created"];

const NO_CLOCK: &str = "the run injected no date, so no date can be compared against it";
const NO_DATE: &str = "the document carries no date this engine can read in the freshness facet, \
                       so no window can be measured from it";
const UNCONFIRMED: &str =
    "nobody confirmed an `asserted` document, so its freshness date starts no \
                        window";
const NO_PAST_DATE: &str =
    "the document carries a date facet whose value this engine cannot read as a date";

/// The date one facet entry states, and `None` for a value that is no date.
fn date(entry: &Entry) -> Option<Date> {
    Date::parse(&entry.value.value.as_scalar()?.text)
}

/// The kinds that may carry `facet`, in declaration order: every kind that no
/// step of its ancestry forbids it on.
fn kinds_with(shape: &Shape, facet: &str) -> Vec<String> {
    shape
        .kinds
        .iter()
        .filter(|kind| {
            !shape
                .ancestry(&kind.name)
                .iter()
                .any(|step| step.forbid.iter().any(|forbidden| forbidden == facet))
        })
        .map(|kind| kind.name.clone())
        .collect()
}

/// `n days`, and `1 day`.
fn days(count: i64) -> String {
    match count {
        1 => "1 day".to_string(),
        _ => format!("{count} days"),
    }
}

/// The window a taxonomy declares on its freshness facet.
struct Window {
    facet: String,
    allowed: i64,
    kinds: Vec<String>,
}

/// `freshness.window.exceeded`.
pub struct WindowExceeded {
    /// `None` where no facet is in the role or it states no window, and the
    /// rule then makes no instance.
    window: Option<Window>,
    state: StateFacet,
}

impl WindowExceeded {
    /// The generation step, in full.
    pub fn over(shape: &Shape) -> Self {
        WindowExceeded {
            window: shape.facet_in_role(FRESHNESS).and_then(|facet| {
                Some(Window {
                    facet: facet.name.clone(),
                    allowed: facet.stale_after_days?,
                    kinds: kinds_with(shape, &facet.name),
                })
            }),
            state: StateFacet::of(shape),
        }
    }

    fn is_terminal(&self, facets: &Mapping) -> bool {
        match self.state.stood(facets) {
            Stood::At(state) => self.state.standing(state) == Standing::Terminal,
            Stood::Undeclared | Stood::NotAState(_) => false,
        }
    }

    /// The verdict on one document at one date.
    fn judge(&self, path: &str, facets: &Mapping, now: Date) -> Outcome {
        let Some(window) = &self.window else {
            return Outcome::Passed;
        };
        if self.is_terminal(facets) {
            return Outcome::Passed;
        }
        if is_asserted(facets) {
            return Outcome::Skipped(UNCONFIRMED.to_string());
        }
        let entry = facets.entry(&window.facet);
        let Some((entry, verified)) = entry.and_then(|entry| Some((entry, date(entry)?))) else {
            return Outcome::Skipped(NO_DATE.to_string());
        };
        let elapsed = now.days_since(verified);
        if elapsed <= window.allowed {
            // A negative count is a date in the future, which is the other
            // rule's finding and no window's.
            return Outcome::Passed;
        }
        let (line, column) = at(Some(entry.key.span));
        Outcome::failed_with(Finding {
            rule: WINDOW,
            severity: Severity::Warn,
            obligation: None,
            path: path.to_string(),
            line,
            column,
            message: format!(
                "`{}` is {verified}, {} ago, and the taxonomy allows {}",
                window.facet,
                days(elapsed),
                window.allowed
            ),
            remediation: format!(
                "read {} against what it describes, correct what is no longer true, and then \
                 write the date of that reading in `{}`. A date with no reading behind it hides \
                 the document from the person who looks for it",
                path, window.facet
            ),
            patch: None,
        })
    }
}

/// Whether the provenance block says that no person confirmed the document.
fn is_asserted(facets: &Mapping) -> bool {
    headwater_doc::provenance(facets)
        .and_then(|block| block.get(WARRANT))
        .and_then(|node| node.value.as_scalar())
        .is_some_and(|scalar| scalar.text == ASSERTED)
}

impl DocumentCheck for WindowExceeded {
    const RULE: &'static str = WINDOW;
    /// Raise the rule version when a rule's behavior changes.
    const VERSION: u32 = 1;
    /// The declaration that admits the date to the view, and the same one that
    /// puts it in the cache key.
    const NEEDS_CLOCK: bool = true;
    /// No emitter target. A document format states no date of a run.
    const EXPORTABLE_AS: ExportTargets = &[];

    fn instantiates(&self, kind: &str) -> bool {
        self.window
            .as_ref()
            .is_some_and(|window| window.kinds.iter().any(|held| held == kind))
    }

    fn evaluate(&self, view: &DocumentView<'_>) -> Outcome {
        let Some(now) = view.now() else {
            return Outcome::Skipped(NO_CLOCK.to_string());
        };
        self.judge(view.path(), view.facets(), now)
    }
}

/// One facet whose value is the date of something that already happened.
struct Dated {
    facet: String,
    kinds: Vec<String>,
}

/// `facet.date.future`.
pub struct FutureDate {
    /// In facet declaration order, so two runs report two findings in one
    /// order.
    dated: Vec<Dated>,
}

impl FutureDate {
    /// The generation step, in full.
    pub fn over(shape: &Shape) -> Self {
        FutureDate {
            dated: shape
                .facets
                .iter()
                .filter(|facet| {
                    facet
                        .role
                        .as_deref()
                        .is_some_and(|role| PAST.contains(&role))
                })
                .map(|facet| Dated {
                    facet: facet.name.clone(),
                    kinds: kinds_with(shape, &facet.name),
                })
                .collect(),
        }
    }

    fn of<'a>(&'a self, kind: &'a str) -> impl Iterator<Item = &'a str> {
        self.dated
            .iter()
            .filter(move |dated| dated.kinds.iter().any(|held| held == kind))
            .map(|dated| dated.facet.as_str())
    }

    /// The verdict on one document at one date.
    fn judge(&self, path: &str, kind: &str, facets: &Mapping, now: Date) -> Outcome {
        let mut findings = Vec::new();
        let mut unreadable = false;
        for facet in self.of(kind) {
            // An absent facet states no date, so there is nothing to compare,
            // and `facet.required.missing` is the rule that reports it.
            let Some(entry) = facets.entry(facet) else {
                continue;
            };
            let Some(stated) = date(entry) else {
                unreadable = true;
                continue;
            };
            let ahead = stated.days_since(now);
            if ahead <= ZONE_ALLOWANCE {
                continue;
            }
            let (line, column) = at(Some(entry.key.span));
            findings.push(Finding {
                rule: FUTURE,
                severity: Severity::Warn,
                obligation: None,
                path: path.to_string(),
                line,
                column,
                message: format!(
                    "`{facet}` is {stated}, {} after the date of this run, {now}",
                    days(ahead)
                ),
                remediation: format!(
                    "write the day it happened in `{facet}` of {path}, as `YYYY-MM-DD`"
                ),
                patch: None,
            });
        }
        match (findings.is_empty(), unreadable) {
            (false, _) => Outcome::Failed(findings),
            (true, true) => Outcome::Skipped(NO_PAST_DATE.to_string()),
            (true, false) => Outcome::Passed,
        }
    }
}

impl DocumentCheck for FutureDate {
    const RULE: &'static str = FUTURE;
    /// Raise the rule version when a rule's behavior changes.
    const VERSION: u32 = 1;
    /// See [`WindowExceeded::NEEDS_CLOCK`].
    const NEEDS_CLOCK: bool = true;
    /// No emitter target. A document format states no date of a run.
    const EXPORTABLE_AS: ExportTargets = &[];

    fn instantiates(&self, kind: &str) -> bool {
        self.of(kind).next().is_some()
    }

    fn evaluate(&self, view: &DocumentView<'_>) -> Outcome {
        let Some(now) = view.now() else {
            return Outcome::Skipped(NO_CLOCK.to_string());
        };
        self.judge(view.path(), view.kind(), view.facets(), now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mapping(source: &str) -> Mapping {
        headwater_yaml::load(source)
            .expect("the source loads")
            .value
            .as_map()
            .expect("a mapping")
            .clone()
    }

    /// A taxonomy with renamed facets, so that a reader which knows the names
    /// of the standard package and not their roles finds nothing here.
    fn shape(window: &str) -> Shape {
        Shape::read(&mapping(&format!(
            "\
facets:
  stage:
    role: state
    values: [{{value: draft, role: initial}}, {{value: live, role: live}}, {{value: gone, role: terminal-replaced}}]
  stage_since: {{role: state_entered, type: date}}
  checked: {{role: freshness, type: date{window}}}
  born: {{role: created, type: date}}
  due: {{type: date}}
kinds:
  record: {{}}
  memo: {{is_a: note}}
  note: {{facets: {{forbid: [checked, stage_since, born]}}}}
"
        )))
        .expect("the shape reads")
    }

    fn now() -> Date {
        Date::parse("2026-12-14").expect("a date")
    }

    fn window(facets: &str) -> Outcome {
        WindowExceeded::over(&shape(", stale_after_days: 30")).judge(
            "a.md",
            &mapping(facets),
            now(),
        )
    }

    fn future(facets: &str) -> Outcome {
        FutureDate::over(&shape("")).judge("a.md", "record", &mapping(facets), now())
    }

    fn skipped(outcome: Outcome) -> String {
        match outcome {
            Outcome::Skipped(reason) => reason,
            other => panic!("{other:?}"),
        }
    }

    fn messages(outcome: Outcome) -> Vec<String> {
        match outcome {
            Outcome::Failed(found) => found
                .into_iter()
                .map(|finding| {
                    assert_eq!(finding.severity, Severity::Warn);
                    assert!(!finding.fixable(), "a fix would forge the date");
                    finding.message
                })
                .collect(),
            other => panic!("{other:?}"),
        }
    }

    /// The boundary: the window allows the thirtieth day and not the next.
    #[test]
    fn the_last_day_of_the_window_passes_and_the_next_one_does_not() {
        assert!(matches!(window("checked: 2026-11-14"), Outcome::Passed));
        assert_eq!(
            messages(window("checked: 2026-11-13")),
            ["`checked` is 2026-11-13, 31 days ago, and the taxonomy allows 30"]
        );
    }

    /// No facet in the role, or no window on it, makes no instance. A kind
    /// that a step of its ancestry forbids the facet on makes none either.
    #[test]
    fn a_taxonomy_with_no_window_and_a_kind_that_forbids_the_facet_make_no_instance() {
        let declared = WindowExceeded::over(&shape(", stale_after_days: 30"));
        assert!(declared.instantiates("record"));
        assert!(!declared.instantiates("note"));
        assert!(!declared.instantiates("memo"), "the parent forbids it");
        assert!(!WindowExceeded::over(&shape("")).instantiates("record"));

        let dated = FutureDate::over(&shape(""));
        assert!(dated.instantiates("record"), "this rule reads no window");
        assert!(!dated.instantiates("note"));
        assert!(!dated.instantiates("memo"));
    }

    /// Only an `asserted` warrant takes a document out, and only a terminal
    /// state does. A terminal document is a pass whatever its date is. A
    /// document at its initial state is read like a live one (HW-DR-0161).
    #[test]
    fn the_warrant_and_the_state_decide_whether_the_window_is_read() {
        let old = "checked: 2020-01-01\n";
        for warrant in ["accepted", "transcribed", "regenerated"] {
            let facets = format!("{old}provenance: {{warrant: {warrant}}}");
            assert_eq!(messages(window(&facets)).len(), 1, "{warrant}");
        }
        assert_eq!(
            skipped(window(&format!("{old}provenance: {{warrant: asserted}}"))),
            UNCONFIRMED
        );
        for state in ["draft", "live"] {
            let facets = format!("{old}stage: {state}");
            assert_eq!(messages(window(&facets)).len(), 1, "{state}");
        }
        for facets in [
            format!("{old}stage: gone"),
            "checked: soon\nstage: gone".to_owned(),
        ] {
            assert!(matches!(window(&facets), Outcome::Passed), "{facets}");
        }
    }

    /// A date nobody can read is a counted skip and never a pass, for each
    /// shape that is no date.
    #[test]
    fn a_date_that_does_not_read_is_a_skip_in_both_rules() {
        for value in ["soon", "2026-02-30", "{from: x}", "~"] {
            let facets = format!("checked: {value}");
            assert_eq!(skipped(window(&facets)), NO_DATE, "{value}");
            assert_eq!(skipped(future(&facets)), NO_PAST_DATE, "{value}");
        }
        assert_eq!(skipped(window("stage: live")), NO_DATE);
        assert!(
            matches!(future("stage: live"), Outcome::Passed),
            "an absent facet states no date"
        );
    }

    /// One finding for each facet in a role of the past, in declaration
    /// order. A date facet with no role can be a deadline, so it is not read.
    #[test]
    fn each_facet_that_says_when_something_happened_is_read() {
        assert_eq!(
            messages(future(
                "born: 2031-01-01\nchecked: 2026-12-16\nstage_since: 2026-12-17\ndue: 2031-01-01"
            )),
            [
                "`stage_since` is 2026-12-17, 3 days after the date of this run, 2026-12-14",
                "`checked` is 2026-12-16, 2 days after the date of this run, 2026-12-14",
                "`born` is 2031-01-01, 1479 days after the date of this run, 2026-12-14",
            ]
        );
        assert!(matches!(
            future("born: 2026-12-15\nchecked: 2026-12-14"),
            Outcome::Passed
        ));
    }

    /// One facet that does not read hides no finding about another.
    #[test]
    fn an_unreadable_facet_does_not_hide_the_finding_beside_it() {
        assert_eq!(
            messages(future("stage_since: soon\nchecked: 2031-01-01")).len(),
            1
        );
    }
}
