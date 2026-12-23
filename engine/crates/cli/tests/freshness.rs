// SPDX-License-Identifier: Apache-2.0
//! What `check` makes of the freshness date of a document, with and without a
//! control that names `freshness.window.exceeded` or `facet.date.future`
//! (#2382, the adopter's R22).
//!
//! # The defect this target exists for
//!
//! `headwater/standard` declares `stale_after_days` on `last_verified`, and
//! `taxonomy audit` alone read it. So a document that a person last verified
//! in 2020, under a window of 30 days, passed a strict run, and so did one
//! whose date was in 2031. Both rules are off unless a control names them
//! (HW-DR-0148), because the package already ships a window and an engine
//! upgrade alone must not give every adopter new findings.
//!
//! # What these cases hold about the clock
//!
//! Both rules read the date of the run, so the same tree gives a different
//! report on another day. HW-DR-0161 states the contract: a run takes one
//! date, a rule that reads it has it in its cache key, and a cached run and a
//! `--no-cache` run agree at one date. The decisive case below writes a cache
//! on the last day inside the window and reads it one day later. A rule that
//! read the date and did not declare it is served yesterday's verdict there.

use crate::common;

use std::path::PathBuf;

const WINDOW: &str = "freshness.window.exceeded";
const FUTURE: &str = "facet.date.future";

/// The date of the issue's measurement.
const TODAY: &str = "2026-12-14";

/// The control that turns one rule on. `OB-FACET-4` is an obligation the
/// standard package declares.
fn control(rule: &str, posture: &str, spares: &str) -> String {
    let name = match rule {
        WINDOW => "WINDOW",
        _ => "FUTURE",
    };
    format!(
        "  controls.CT-FRESH-{name}:\n    mechanism: check:{rule}\n    discharges: \
         [OB-FACET-4]\n    trigger: pull_request\n    posture: {posture}\n{spares}    acts: \
         detective\n"
    )
}

/// Both controls at one posture.
fn both(posture: &str) -> String {
    format!(
        "{}{}",
        control(WINDOW, posture, ""),
        control(FUTURE, posture, "")
    )
}

/// A window of 30 days, where the package states 180.
const THIRTY: &str = "override:\n  facets.last_verified.stale_after_days: 30\n";

fn vendored_version() -> String {
    let text = std::fs::read_to_string(common::repository().join(".headwater/taxonomy.yml"))
        .expect("the consumer declaration reads");
    text.lines()
        .map(str::trim)
        .find_map(|line| line.strip_prefix("version: "))
        .expect("the declaration pins a version")
        .to_string()
}

const ACCEPTED: &str = "  warrant: accepted\n  accepted_by: a.person\n";
const ASSERTED: &str = "  warrant: asserted\n";

/// One decision, with the members a case varies.
struct Decision {
    number: usize,
    status: &'static str,
    status_since: &'static str,
    last_verified: &'static str,
    warrant: &'static str,
}

impl Decision {
    /// A decision a person accepted, at `current` since a date no case reads.
    fn verified(number: usize, last_verified: &'static str) -> Decision {
        Decision {
            number,
            status: "current",
            status_since: "2020-01-01",
            last_verified,
            warrant: ACCEPTED,
        }
    }

    fn path(&self) -> String {
        format!("docs/decisions/{:04}-a-decision.md", self.number)
    }

    fn text(&self) -> String {
        format!(
            "---\nid: ACME-DR-{number:04}\ntitle: Decision {number}\nstatus: {status}\n\
             status_since: {since}\nlast_verified: {verified}\nsummary: The decision with \
             number {number}.\nprovenance:\n{warrant}  agency: human\n  evidence_basis: \
             unevidenced\n---\n\n# Decision {number}\n\n## Context\n\nA fixture.\n\n## \
             Decision\n\nIt is dated.\n\n## Consequences\n\nThe check reads it.\n",
            number = self.number,
            status = self.status,
            since = self.status_since,
            verified = self.last_verified,
            warrant = self.warrant,
        )
    }
}

struct Root {
    at: PathBuf,
}

impl Root {
    /// A corpus of `decisions` over the vendored package with no bundle.
    /// `add` is the overlay's `add` block and `rest` is every block after it.
    fn new(label: &str, add: &str, rest: &str, decisions: &[Decision]) -> Root {
        let at = common::scratch_base().join(format!(
            "headwater-cli-freshness-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the root is made");
        copy(
            &common::repository().join(".headwater/packages/headwater-standard"),
            &at.join(".headwater/packages/headwater-standard"),
        );
        let root = Root { at };
        root.write(
            ".headwater/taxonomy.yml",
            &format!(
                "taxonomy:\n  package: headwater/standard\n  version: {}\n  bundles: []\n  \
                 overlay: .headwater/overlay.yml\ncorpus:\n  root: docs\n",
                vendored_version()
            ),
        );
        let add = match add.is_empty() {
            true => String::new(),
            false => format!("add:\n{add}"),
        };
        root.write(
            ".headwater/overlay.yml",
            &format!("namespace: ACME\n{add}{rest}"),
        );
        for decision in decisions {
            root.write(&decision.path(), &decision.text());
            root.write(
                &format!(".headwater/ids/decision_id/ACME-DR-{:04}", decision.number),
                &format!("{}\n", decision.path()),
            );
        }
        let resolved = root.run(&["taxonomy", "resolve"]);
        assert_eq!(
            resolved.code,
            Some(0),
            "the scratch corpus resolves\n{resolved:?}"
        );
        root
    }

    fn write(&self, path: &str, text: &str) {
        let to = self.at.join(path);
        std::fs::create_dir_all(to.parent().expect("it has a parent"))
            .expect("the directory is there");
        std::fs::write(to, text).expect("the file writes");
    }

    fn run(&self, arguments: &[&str]) -> Ran {
        let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_headwater"));
        common::fence(&mut command, &self.at);
        let output = command
            .args(arguments)
            .arg("--root")
            .arg(&self.at)
            .output()
            .expect("the binary runs");
        Ran {
            code: output.status.code(),
            out: String::from_utf8_lossy(&output.stdout).into_owned(),
            err: String::from_utf8_lossy(&output.stderr).into_owned(),
        }
    }

    /// A strict run at `now`, with `more` arguments.
    fn strict(&self, now: &str, more: &[&str]) -> Ran {
        let mut arguments = vec!["check", "--strict", "--now", now];
        arguments.extend_from_slice(more);
        self.run(&arguments)
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

/// The two streams held apart, because a run statistic on standard error
/// differs between a cached run and an uncached one by design.
#[derive(Debug)]
struct Ran {
    code: Option<i32>,
    out: String,
    err: String,
}

impl Ran {
    /// The path, the severity and the message of each finding of `rule`. The
    /// text report wraps a message and opens the remediation with `fix: `, so
    /// the lines between the two are joined.
    fn of(&self, rule: &str) -> Vec<String> {
        let lines: Vec<&str> = self.out.lines().map(str::trim).collect();
        (1..lines.len())
            .filter(|at| {
                lines[*at].starts_with(&format!("{rule} ("))
                    || lines[*at].starts_with(&format!("{rule}: "))
            })
            .map(|at| {
                let message: Vec<&str> = lines[at..]
                    .iter()
                    .copied()
                    .take_while(|line| !line.starts_with("fix: "))
                    .collect();
                let message = message.join(" ");
                let message = message.split_once(": ").map_or("", |(_, rest)| rest);
                format!("{} {message}", lines[at - 1])
            })
            .collect()
    }

    /// Whether the report counts an instance of `rule`.
    fn instantiates(&self, rule: &str) -> bool {
        self.out
            .lines()
            .any(|line| line.trim_start().ends_with(&format!("instances of {rule}")))
    }
}

fn copy(from: &std::path::Path, to: &std::path::Path) {
    std::fs::create_dir_all(to).expect("the directory is there");
    for entry in std::fs::read_dir(from).expect("the fixture directory reads") {
        let entry = entry.expect("the entry reads");
        let target = to.join(entry.file_name());
        match entry.file_type().expect("the file type reads").is_dir() {
            true => copy(&entry.path(), &target),
            false => {
                std::fs::copy(entry.path(), &target).expect("the fixture copies");
            }
        }
    }
}

/// The decisive case. A document verified on 2026-11-14 is 30 days old on
/// 2026-12-14, the last day a window of 30 days allows. The cache that day
/// writes holds a pass, and one day later the same tree and the same cache
/// give one finding and the bytes that `--no-cache` gives.
#[test]
fn a_cache_written_on_the_last_day_of_the_window_does_not_answer_the_day_after() {
    let root = Root::new(
        "decisive",
        &both("advisory"),
        THIRTY,
        &[
            Decision::verified(1, "2026-11-14"),
            Decision::verified(2, "2026-12-01"),
        ],
    );
    let inside = root.strict(TODAY, &[]);
    assert!(inside.instantiates(WINDOW), "{inside:?}");
    assert!(inside.of(WINDOW).is_empty(), "{}", inside.out);

    let warm = root.strict("2026-12-15", &[]);
    assert_eq!(
        warm.of(WINDOW),
        vec![
            "docs/decisions/0001-a-decision.md:6:1 ▲ warn `last_verified` is 2026-11-14, 31 \
             days ago, and the taxonomy allows 30"
        ],
        "{}",
        warm.out
    );
    let cold = root.strict("2026-12-15", &["--no-cache"]);
    assert_eq!(warm.out, cold.out);
}

/// The issue's fixture: a document verified in 2020 and one dated 2031 give
/// one finding each, each from its own rule, and one inside the window gives
/// none.
#[test]
fn a_document_past_the_window_and_one_in_the_future_give_one_finding_each() {
    let root = Root::new(
        "issue",
        &both("advisory"),
        THIRTY,
        &[
            Decision::verified(1, "2020-01-01"),
            Decision::verified(2, "2031-01-01"),
            Decision::verified(3, "2026-12-01"),
        ],
    );
    let ran = root.strict(TODAY, &[]);
    assert_eq!(
        ran.of(WINDOW),
        vec![
            "docs/decisions/0001-a-decision.md:6:1 ▲ warn `last_verified` is 2020-01-01, 2539 \
             days ago, and the taxonomy allows 30"
        ],
        "{}",
        ran.out
    );
    assert_eq!(
        ran.of(FUTURE),
        vec![
            "docs/decisions/0002-a-decision.md:6:1 ▲ warn `last_verified` is 2031-01-01, 1479 \
             days after the date of this run, 2026-12-14"
        ],
        "{}",
        ran.out
    );
    assert_eq!(ran.code, Some(0), "an advisory control does not gate");
}

/// Where no control names the rules, the package's own window of 180 days
/// gives no finding and no instance, and the register does not report either
/// rule as unbound. A control that names one rule does not turn on the other.
#[test]
fn a_corpus_whose_controls_name_neither_rule_sees_neither() {
    let dated = || {
        [
            Decision::verified(1, "2020-01-01"),
            Decision::verified(2, "2031-01-01"),
        ]
    };
    let root = Root::new("off", "", "", &dated());
    let ran = root.strict(TODAY, &[]);
    for rule in [WINDOW, FUTURE] {
        assert!(ran.of(rule).is_empty(), "{}", ran.out);
        assert!(!ran.instantiates(rule), "{}", ran.out);
    }
    assert!(
        ran.out
            .contains("every rule this engine carries reaches one obligation"),
        "{}",
        ran.out
    );
    assert_eq!(ran.code, Some(0), "{ran:?}");

    for (on, off) in [(WINDOW, FUTURE), (FUTURE, WINDOW)] {
        let root = Root::new(
            &format!("only-{on}"),
            &control(on, "advisory", ""),
            "",
            &dated(),
        );
        let ran = root.strict(TODAY, &[]);
        assert_eq!(ran.of(on).len(), 1, "{}", ran.out);
        assert!(!ran.instantiates(off), "{}", ran.out);
    }
}

/// A taxonomy that states no window asks nothing about age, so the window
/// rule makes no instance even where a control names it. The future rule
/// reads no window and still runs.
///
/// `taxonomy resolve` refuses such a taxonomy: the core of `headwater/standard`
/// requires a facet in the freshness role, and one in that role must state its
/// window ([the taxonomy model](../../../../docs/spec/taxonomy-model.md#the-immutable-core)).
/// So the case takes the line out of the lock, which is where `check` reads it.
#[test]
fn a_corpus_that_declares_no_window_gives_no_window_finding() {
    let root = Root::new(
        "no-window",
        &both("blocking"),
        THIRTY,
        &[
            Decision::verified(1, "2020-01-01"),
            Decision::verified(2, "2031-01-01"),
        ],
    );
    let lock = root.at.join(".headwater/taxonomy.lock");
    let text = std::fs::read_to_string(&lock).expect("the lock reads");
    let without: String = text
        .lines()
        .filter(|line| !line.trim_start().starts_with("stale_after_days:"))
        .map(|line| format!("{line}\n"))
        .collect();
    assert_ne!(text, without, "the lock stated a window");
    std::fs::write(&lock, &without).expect("the lock writes");
    // The lock states a digest of its taxonomy, and a run refuses one that does
    // not match. The refusal names both digests, so the case writes the second
    // in place of the first.
    let refused = root.strict(TODAY, &[]);
    let digests: Vec<&str> = refused
        .err
        .split_whitespace()
        .filter_map(|word| word.find("sha256:").map(|at| &word[at..]))
        .map(|word| word.trim_end_matches('.'))
        .collect();
    assert_eq!(digests.len(), 2, "{}", refused.err);
    std::fs::write(&lock, without.replace(digests[0], digests[1])).expect("the lock writes");

    let ran = root.strict(TODAY, &[]);
    assert!(ran.of(WINDOW).is_empty(), "{}", ran.out);
    assert!(!ran.instantiates(WINDOW), "{}", ran.out);
    assert_eq!(ran.of(FUTURE).len(), 1, "{}{}", ran.out, ran.err);
}

/// The sentence of the taxonomy model that requires a freshness window, as
/// both refusals cite it.
const WINDOW_REQUIRED: &str =
    "A freshness window is required (docs/spec/taxonomy-model.md#the-immutable-core)";

/// A taxonomy on `headwater/standard` that keeps no window is refused by
/// `taxonomy resolve` and by `taxonomy validate`, on either of two paths: an
/// overlay that takes the window off the freshness facet meets context safety,
/// and one that takes the freshness role away meets the core. Each refusal
/// names the sentence that requires the window and tells a team with no
/// review cycle to set a long one, and the lock does not move.
#[test]
fn a_taxonomy_with_no_freshness_window_is_refused_with_the_sentence_that_requires_one_and_the_long_window_remedy(
) {
    let root = Root::new("window-required", "", "", &[]);
    let lock = root.at.join(".headwater/taxonomy.lock");
    let before = std::fs::read(&lock).expect("the lock reads");
    let cases = [
        (
            "remove:\n  - facets.last_verified.stale_after_days\n",
            "context safety",
            "`override: {facets.last_verified.stale_after_days: 3650}`",
        ),
        (
            "override:\n  facets.last_verified.role: carried\n",
            "the core requires facet_role: freshness",
            "sets a long `stale_after_days` on it, such as 3650",
        ),
        (
            "remove:\n  - facets.last_verified\n",
            "the core requires facet_role: freshness",
            "sets a long `stale_after_days` on it, such as 3650",
        ),
    ];
    for (overlay, refusal, remedy) in cases {
        root.write(
            ".headwater/overlay.yml",
            &format!("namespace: ACME\n{overlay}"),
        );
        for verb in ["resolve", "validate"] {
            let ran = root.run(&["taxonomy", verb]);
            assert_eq!(ran.code, Some(1), "{verb} over {overlay}\n{ran:?}");
            for wanted in [refusal, WINDOW_REQUIRED, "no review cycle", remedy] {
                assert!(
                    ran.err.contains(wanted),
                    "{verb} over {overlay} does not say {wanted:?}\n{}",
                    ran.err
                );
            }
            assert_eq!(
                std::fs::read(&lock).expect("the lock reads"),
                before,
                "{verb} over {overlay} moved the lock"
            );
        }
    }
    // The remedy the refusal prints is an overlay line that resolves.
    root.write(
        ".headwater/overlay.yml",
        "namespace: ACME\noverride: {facets.last_verified.stale_after_days: 3650}\n",
    );
    let ran = root.run(&["taxonomy", "resolve"]);
    assert_eq!(ran.code, Some(0), "the long window resolves\n{ran:?}");
    let text = std::fs::read_to_string(&lock).expect("the lock reads");
    assert!(text.contains("stale_after_days: 3650"), "{text}");
}

/// Nobody confirmed an `asserted` document, so its age is a counted skip and
/// not a finding. Nothing re-verifies a document at a terminal state, so it
/// owes nothing. Both still owe a date that is not in the future.
#[test]
fn an_asserted_document_and_a_terminal_one_give_no_window_finding() {
    let root = Root::new(
        "exempt",
        &both("advisory"),
        THIRTY,
        &[
            Decision {
                warrant: ASSERTED,
                ..Decision::verified(1, "2020-01-01")
            },
            Decision {
                status: "superseded",
                ..Decision::verified(2, "2020-01-01")
            },
            Decision {
                warrant: ASSERTED,
                ..Decision::verified(3, "2031-01-01")
            },
            Decision {
                status: "superseded",
                ..Decision::verified(4, "2031-01-01")
            },
        ],
    );
    let ran = root.strict(TODAY, &[]);
    assert!(ran.of(WINDOW).is_empty(), "{}", ran.out);
    assert!(
        ran.out.contains("nobody confirmed an `asserted` document"),
        "the skip states its reason\n{}",
        ran.out
    );
    assert_eq!(ran.of(FUTURE).len(), 2, "{}", ran.out);
}

/// A person east of Greenwich writes a local date that is one day ahead of
/// the engine's UTC day, so one day ahead is not the future and two days are.
/// The date a document entered its state is read beside the freshness date.
#[test]
fn a_date_is_in_the_future_past_one_day_ahead() {
    let root = Root::new(
        "ahead",
        &both("advisory"),
        THIRTY,
        &[
            Decision {
                status_since: "2026-12-15",
                ..Decision::verified(1, "2026-12-15")
            },
            Decision::verified(2, "2026-12-16"),
            Decision {
                status_since: "2026-12-16",
                ..Decision::verified(3, "2026-12-14")
            },
        ],
    );
    let found: Vec<String> = root.strict(TODAY, &[]).of(FUTURE);
    assert_eq!(
        found,
        vec![
            "docs/decisions/0002-a-decision.md:6:1 ▲ warn `last_verified` is 2026-12-16, 2 days \
             after the date of this run, 2026-12-14",
            "docs/decisions/0003-a-decision.md:5:1 ▲ warn `status_since` is 2026-12-16, 2 days \
             after the date of this run, 2026-12-14",
        ]
    );
}

/// Time alone fails a strict run only where the team wrote `blocking`, and
/// `spares: [existing]` takes the calendar out of a blocking control: the
/// unchanged document that went stale overnight stood before the change.
#[test]
fn time_alone_fails_a_strict_run_only_where_a_control_blocks_and_spares_nothing() {
    let stale_tomorrow = || {
        [
            Decision::verified(1, "2026-11-14"),
            Decision::verified(2, "2026-12-01"),
        ]
    };
    let exits = |label: &str, posture: &str, spares: &str, change: bool| -> Vec<Option<i32>> {
        let root = Root::new(
            label,
            &control(WINDOW, posture, spares),
            THIRTY,
            &stale_tomorrow(),
        );
        let touched = Decision::verified(2, "2026-12-01");
        let prior = root.at.join("prior.md");
        root.write(
            "prior.md",
            &touched.text().replace("A fixture.", "It stood."),
        );
        root.write(
            "manifest",
            &format!(
                "headwater change 1\nprior\t{}\t{}\n",
                touched.path(),
                prior.to_string_lossy()
            ),
        );
        let manifest = root.at.join("manifest").to_string_lossy().into_owned();
        let more: Vec<&str> = match change {
            true => vec!["--change", &manifest],
            false => Vec::new(),
        };
        [TODAY, "2026-12-15"]
            .iter()
            .map(|now| {
                let ran = root.strict(now, &more);
                // The finding is there on the second day in every arm, so an
                // exit of 0 is the gate that let it through.
                assert_eq!(
                    ran.of(WINDOW).len(),
                    usize::from(*now != TODAY),
                    "{}",
                    ran.out
                );
                ran.code
            })
            .collect()
    };
    assert_eq!(exits("advisory", "advisory", "", false), [Some(0), Some(0)]);
    assert_eq!(exits("blocking", "blocking", "", false), [Some(0), Some(1)]);
    assert_eq!(
        exits("blocking-change", "blocking", "", true),
        [Some(0), Some(1)]
    );
    assert_eq!(
        exits(
            "blocking-spares",
            "blocking",
            "    spares: [existing]\n",
            true
        ),
        [Some(0), Some(0)]
    );
}
