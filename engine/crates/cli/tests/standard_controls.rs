// SPDX-License-Identifier: Apache-2.0
//! Every rule the engine carries reaches one obligation of `headwater/standard`
//! (#1212, #1492).
//!
//! A rule reaches an obligation only through a control of the package that
//! names it, and nothing tied a new rule to its control. So
//! `lifecycle.state.not_set_by_edge` landed with #1198 and reached no
//! obligation, and only a reader of the printed register saw it, and twelve
//! rules had done the same by the time HW-OBL-0170 counted them. This file
//! copies the maintained package into a root, runs `headwater check` over it
//! and reads the register block. The first case below fails on every rule that
//! reaches no single obligation and names each one, so a new rule that ships
//! without its control fails here.
//!
//! The lifecycle table holds all eight lifecycle rules the engine carries, and
//! the second case reads the obligation, posture and promotion each control of
//! that family declares, which the register counts without naming.

use crate::common;
use common::Root;

/// The lifecycle rules that a control of the package names, one row each:
/// the rule, the one obligation its control discharges, the posture, and the
/// promotion record that states why the posture stands.
const LIFECYCLE: [(&str, &str, &str, &str); 8] = [
    (
        "lifecycle.transition.not_permitted",
        "OB-LIFE-1",
        "blocking",
        "final_posture",
    ),
    (
        "lifecycle.state.not_admitted",
        "OB-LIFE-2",
        "blocking",
        "final_posture",
    ),
    (
        "lifecycle.dependency.on_terminal",
        "OB-LIFE-3",
        "advisory",
        "permanently_advisory",
    ),
    (
        "lifecycle.deletion.not_permitted",
        "OB-LIFE-4",
        "blocking",
        "final_posture",
    ),
    (
        "lifecycle.dependency.on_initial",
        "OB-LIFE-5",
        "advisory",
        "permanently_advisory",
    ),
    (
        "lifecycle.state.not_set_by_edge",
        "OB-LIFE-6",
        "blocking",
        "final_posture",
    ),
    (
        "lifecycle.state.set_twice",
        "OB-LIFE-7",
        "advisory",
        "permanently_advisory",
    ),
    (
        "lifecycle.state.set_after_initial",
        "OB-LIFE-8",
        "advisory",
        "permanently_advisory",
    ),
];

#[test]
fn every_lifecycle_rule_reaches_one_obligation_of_the_standard_package() {
    let root = Root::shaped("standard-controls", |_| {});
    let ran = root.run(&["check"]);
    // The register wraps a line at the report's width, and a rule bound to
    // two obligations prints a line long enough to wrap, so the case reads the
    // output with each run of whitespace folded to one space.
    let flat = ran.out.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        flat.contains("so it names none")
            || flat.contains("every rule this engine carries reaches one obligation"),
        "the register block is not in the output, so this case reads nothing: {ran:?}"
    );
    // The register prints a line for a rule only where the rule reaches no
    // obligation or more than one, and each such line opens with the rule.
    let unbound: Vec<&str> = LIFECYCLE
        .into_iter()
        .map(|(rule, ..)| rule)
        .filter(|rule| flat.contains(&format!(" {rule} reaches ")))
        .collect();
    assert!(
        unbound.is_empty(),
        "these lifecycle rules reach no single obligation of headwater/standard: {unbound:?}"
    );
}

/// The rules that may reach no single obligation of `headwater/standard`, each
/// with the reason it stands outside the package. A rule is named here one at
/// a time and never by a pattern, so a new rule that ships without a control
/// fails the case below and names itself (#1492).
///
/// 4.31.0 bound every rule of its day. A rule that ships in an engine patch
/// reaches no obligation until the next release of the package, because a
/// package that names it needs a new version and a higher engine floor.
const EXCEPTIONS: &[(&str, &str)] = &[
    (
        "lifecycle.successor.absent",
        "it ships in an engine patch, and the next headwater/standard release binds it to an \
         advisory control (#2404)",
    ),
    (
        "taxonomy.overlay.unread",
        "it ships in an engine release with no change of the package, and no \
         headwater/standard release binds it yet (#2759)",
    ),
    (
        "taxonomy.shelf.unread",
        "it ships in an engine release with no change of the package, and no \
         headwater/standard release binds it yet (#2818)",
    ),
];

/// Every rule the engine carries reaches exactly one obligation of the
/// maintained package, except the rules [`EXCEPTIONS`] names (#1492,
/// HW-OBL-0170). The register prints a line for each rule that reaches none
/// or several, so the set of rules on those lines is the set this case holds.
/// A register-line count would not name the rule, and a list of the bound
/// rules would not see a new one.
#[test]
fn every_rule_reaches_one_obligation_of_the_standard_package() {
    let root = Root::shaped("standard-controls-every-rule", |_| {});
    let unbound = unbound_rules(&root);
    let mut expected: Vec<String> = EXCEPTIONS
        .iter()
        .map(|(rule, _)| (*rule).to_owned())
        .collect();
    expected.sort_unstable();
    let unexpected: Vec<&String> = unbound
        .iter()
        .filter(|rule| !expected.contains(rule))
        .collect();
    let stale: Vec<&String> = expected
        .iter()
        .filter(|rule| !unbound.contains(rule))
        .collect();
    assert!(
        unexpected.is_empty(),
        "these rules reach no single obligation of headwater/standard, so the register names none for each: {unexpected:?}"
    );
    assert!(
        stale.is_empty(),
        "these exceptions now reach one obligation, so remove them from EXCEPTIONS: {stale:?}"
    );
}

/// An opt-in rule that no control of the package names makes no instance, so
/// the register does not name it as a rule that reaches no obligation, and
/// [`EXCEPTIONS`] needs no row for it (HW-DR-0148). The package names no control for
/// `census.document.untyped`, `census.front_matter.missing`,
/// `shelf.layout.not_met` or either freshness rule, so they are the case. The package ships the window that one of them reads, and it still
/// turns neither on (HW-DR-0161). A register that listed every entry of
/// `RULES` names them here.
#[test]
fn an_opt_in_rule_that_no_control_names_is_not_unbound() {
    let root = Root::shaped("standard-controls-opt-in", |_| {});
    let unbound = unbound_rules(&root);
    for opt_in in [
        "census.document.untyped",
        "census.front_matter.missing",
        "shelf.layout.not_met",
        "freshness.window.exceeded",
        "facet.date.future",
    ] {
        assert!(!unbound.iter().any(|rule| rule == opt_in), "{unbound:?}");
    }
}

/// The case above passes when [`unbound_rules`] reads nothing, so this case
/// removes one control from the package copy and holds that the reader names
/// its rule and no other. A reader that matched the wrong word, or none, goes
/// red here rather than passing the case above vacuously.
#[test]
fn the_register_reader_names_the_rule_whose_control_is_removed() {
    let root = Root::shaped("standard-controls-one-removed", |at| {
        let path = at.join(".headwater/packages/headwater-standard/taxonomy.yml");
        let taxonomy = std::fs::read_to_string(&path).expect("the package copy reads");
        let block = control_of(&taxonomy, "facet.value.blank");
        let without = taxonomy.replacen(block, "", 1);
        assert_ne!(without, taxonomy, "the control is removed");
        std::fs::write(&path, without).expect("the package copy writes");
    });
    let named: Vec<String> = unbound_rules(&root)
        .into_iter()
        .filter(|rule| !EXCEPTIONS.iter().any(|(excepted, _)| excepted == rule))
        .collect();
    assert_eq!(named, ["facet.value.blank"]);
}

/// The rules the register of one `headwater check` run names as reaching no
/// single obligation, sorted and each once.
fn unbound_rules(root: &Root) -> Vec<String> {
    let ran = root.run(&["check"]);
    assert!(
        ran.out.contains("so it names none")
            || ran
                .out
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .contains("every rule this engine carries reaches one obligation"),
        "the register block is not in the output, so this case reads nothing: {ran:?}"
    );
    unbound_in(&ran.out, &headwater_check::RULES)
}

/// The rules that the text of a report names as reaching no single
/// obligation. The register wraps a line at the report's width, so the text
/// is read with each run of whitespace folded to one space. Each such line
/// opens with the rule, and the next word is `reaches`.
///
/// Two readings are joined, and neither filters a rule by its characters. The
/// first takes each rule the engine carries, `rules`, whose name stands before
/// `reaches`. The second takes every dotted word before `reaches`, so a name
/// that `rules` does not list is seen too. Before round 1 of the verify of
/// #1492 the reader kept a word only where every character was a lower-case
/// letter, a dot or an underscore, and a rule whose name held a digit or a
/// hyphen passed unseen.
fn unbound_in(out: &str, rules: &[&str]) -> Vec<String> {
    let flat = format!(" {} ", out.split_whitespace().collect::<Vec<_>>().join(" "));
    let mut unbound: Vec<String> = rules
        .iter()
        .filter(|rule| flat.contains(&format!(" {rule} reaches ")))
        .map(|rule| (*rule).to_owned())
        .collect();
    let words: Vec<&str> = flat.split(' ').collect();
    unbound.extend(
        words
            .windows(2)
            .filter(|pair| pair[1] == "reaches" && pair[0].contains('.'))
            .map(|pair| pair[0].to_owned()),
    );
    unbound.sort_unstable();
    unbound.dedup();
    unbound
}

/// The reader keeps a rule whose name holds a digit or a hyphen, both when the
/// engine lists the rule and when it does not, and it keeps a line the report
/// wrapped. This is the mutant that survived round 1 of the verify of #1492:
/// `language.outside_root2.refused` and `language.outside-root.refused`.
#[test]
fn the_register_reader_keeps_a_rule_named_with_a_digit_or_a_hyphen() {
    let out = "  register\n    language.outside_root2.refused reaches no obligation, so it\n      names none\n    language.outside-root.refused reaches no obligation, so it names none\n    every rule this engine carries reaches one obligation\n";
    assert_eq!(
        unbound_in(out, &["language.outside_root2.refused"]),
        [
            "language.outside-root.refused",
            "language.outside_root2.refused"
        ]
    );
    assert_eq!(
        unbound_in(out, &[]),
        [
            "language.outside-root.refused",
            "language.outside_root2.refused"
        ]
    );
    assert!(unbound_in(
        "    every rule this engine carries reaches one obligation\n",
        &["facet.value.blank"]
    )
    .is_empty());
}

/// The rules outside the lifecycle family that 4.14.0 bound, one row each in
/// the shape of [`LIFECYCLE`] (#1492). The case above sees a rule that reaches
/// no obligation. It does not see a control that moved to another obligation
/// or another posture, so the case below holds what each control promises.
const BOUND_IN_4_14: [(&str, &str, &str, &str); 12] = [
    ("facet.value.blank", "OB-FACET-3", "advisory", "criteria"),
    (
        "warrant.value.not_permitted",
        "OB-WARRANT-3",
        "advisory",
        "criteria",
    ),
    (
        "warrant.acceptance.unpaired",
        "OB-WARRANT-4",
        "advisory",
        "criteria",
    ),
    (
        "relation.target.verification.suspect",
        "OB-REL-8",
        "advisory",
        "permanently_advisory",
    ),
    (
        "relation.pair.invalid",
        "OB-REL-9",
        "advisory",
        "permanently_advisory",
    ),
    (
        "taxonomy.pin.diverged",
        "OB-PIN-1",
        "blocking",
        "final_posture",
    ),
    ("import.pin.unread", "OB-PIN-1", "blocking", "final_posture"),
    (
        "harvest.pin.unread",
        "OB-PIN-1",
        "blocking",
        "final_posture",
    ),
    (
        "language.outside_root.refused",
        "OB-LANG-4",
        "advisory",
        "criteria",
    ),
    (
        "surface.command.undeclared",
        "OB-SURF-1",
        "advisory",
        "permanently_advisory",
    ),
    (
        "surface.local_path.instructed",
        "OB-SURF-2",
        "advisory",
        "permanently_advisory",
    ),
    (
        "control.observation.invalid",
        "OB-REG-3",
        "advisory",
        "criteria",
    ),
];

/// The rule that 4.17.0 bound, in the same shape (#1832). It is permanently
/// advisory because its remedy has two directions, and only the author knows
/// which one is true of the document.
const BOUND_IN_4_17: [(&str, &str, &str, &str); 1] = [(
    "warrant.acceptance.at_initial",
    "OB-WARRANT-5",
    "advisory",
    "permanently_advisory",
)];

/// The rule that 4.19.0 bound, in the same shape (#1977). It is permanently
/// advisory because whether a prose mention is a dependency, and which
/// relation it is, only the author knows.
const BOUND_IN_4_19: [(&str, &str, &str, &str); 1] = [(
    "relation.mention.undeclared",
    "OB-REL-10",
    "advisory",
    "permanently_advisory",
)];

/// The rule that 4.20.0 bound, in the same shape (#1639). It is advisory with
/// promotion criteria rather than permanently advisory, because its remedy is
/// mechanical and total and its finding is already an error.
const BOUND_IN_4_20: [(&str, &str, &str, &str); 1] = [(
    "relation.key.outside_block",
    "OB-REL-11",
    "advisory",
    "criteria",
)];

/// The rule that 4.26.0 bound, in the same shape (#1975). It is blocking at a
/// final posture, because it makes the comparison `taxonomy resolve --check`
/// makes on its cheap half, and its remedy, a resolve, is mechanical and total.
const BOUND_IN_4_26: [(&str, &str, &str, &str); 1] = [(
    "taxonomy.lock.stale",
    "OB-LOCK-1",
    "blocking",
    "final_posture",
)];

/// The rule that 4.28.0 bound, in the same shape (#2090). It is permanently
/// advisory, because its remedy is a shorter summary, a narrower projection or
/// a larger budget, and only the author knows which one is right.
const BOUND_IN_4_28: [(&str, &str, &str, &str); 1] = [(
    "projection.budget.exceeded",
    "OB-AGENT-1",
    "advisory",
    "permanently_advisory",
)];

/// The rule that 4.29.0 bound, in the same shape (#2099). It is advisory with
/// promotion criteria, as `CT-LANG-4` is: its severity is already an error, so
/// it stops a strict run, and its remedy is a rewrite of a pattern.
const BOUND_IN_4_29: [(&str, &str, &str, &str); 1] = [(
    "relation.scope.unmatched",
    "OB-REL-13",
    "advisory",
    "criteria",
)];

/// The rule that 4.30.0 bound, in the same shape (#2101). It is advisory with
/// promotion criteria: its severity is already an error, and its remedy is a
/// judgment between moving the file and editing the value.
const BOUND_IN_4_30: [(&str, &str, &str, &str); 1] = [(
    "shelf.bound_facet.disagrees",
    "OB-PLACE-2",
    "advisory",
    "criteria",
)];

/// The rules that 4.31.0 bound, in the same shape (#1492, HW-OBL-0171). The
/// type rule is advisory with promotion criteria: its severity is already an
/// error, and its remedy is a value the author writes. The discriminator rule
/// and the placeholder rule were the two rows of [`EXCEPTIONS`]. The first
/// binds to the classification obligation that its row named. The second
/// binds to a new obligation, because `OB-SECT-1` is about a heading and a
/// placeholder is also a facet value.
const BOUND_IN_4_31: [(&str, &str, &str, &str); 3] = [
    (
        "facet.value.not_of_type",
        "OB-FACET-4",
        "advisory",
        "criteria",
    ),
    (
        "shelf.discriminator.unresolved",
        "OB-COV-1",
        "advisory",
        "criteria",
    ),
    (
        "scaffold.placeholder.unwritten",
        "OB-SECT-2",
        "advisory",
        "criteria",
    ),
];

/// The rule that 5.1.0 bound, in the same shape (#1492, HW-OBL-0030). The
/// shape rule is advisory with promotion criteria, as the two warrant rules
/// beside it are: its severity is already an error, and its remedy is a
/// choice between a misspelling and an intent that the author makes.
const BOUND_IN_5_1: [(&str, &str, &str, &str); 1] = [(
    "provenance.shape.invalid",
    "OB-WARRANT-6",
    "advisory",
    "criteria",
)];

/// The rule that 5.2.0 bound, in the same shape (#1491, HW-OBL-0038). It is
/// advisory with promotion criteria, as `shelf.discriminator.unresolved` is:
/// its severity is already an error, and its remedy is a choice between
/// deleting the file and restoring the declaration that the author makes.
const BOUND_IN_5_2: [(&str, &str, &str, &str); 1] = [(
    "generated.marker.unclaimed",
    "OB-COV-2",
    "advisory",
    "criteria",
)];

/// The rule that 5.4.0 bound, in the same shape (#1721). It is advisory with
/// promotion criteria, as `relation.scope.unmatched` is: its severity is
/// already an error, and its remedy is mechanical, because the back-link takes
/// the value its source end owns.
const BOUND_IN_5_4: [(&str, &str, &str, &str); 1] = [(
    "relation.attribute.diverged",
    "OB-REL-14",
    "advisory",
    "criteria",
)];

/// The rule that 5.11.0 bound, in the same shape (#1737). It is advisory with
/// promotion criteria, as `generated.marker.unclaimed` is: its severity is
/// already an error, and its remedy is a choice between repairing, moving and
/// excluding the entry that the author makes.
const BOUND_IN_5_11: [(&str, &str, &str, &str); 1] =
    [("census.entry.unread", "OB-COV-1", "advisory", "criteria")];

/// The two rules that 5.12.0 bound (#2376). `warrant.evidence.absent` is
/// permanently advisory, as `warrant.evidence.unsupported` is: the author
/// picks among three repairs. `provenance.member.missing` is advisory with
/// promotion criteria, as `provenance.shape.invalid` is: its severity is
/// already an error.
const BOUND_IN_5_12: [(&str, &str, &str, &str); 2] = [
    (
        "warrant.evidence.absent",
        "OB-WARRANT-7",
        "advisory",
        "permanently_advisory",
    ),
    (
        "provenance.member.missing",
        "OB-WARRANT-8",
        "advisory",
        "criteria",
    ),
];

/// The declaration of the one control of the maintained package whose
/// mechanism is `check:<rule>`. Controls sit one to a block, a blank line
/// separates two blocks, and each block opens with its identifier.
fn control_of<'a>(taxonomy: &'a str, rule: &str) -> &'a str {
    let at = taxonomy
        .find("\ncontrols:\n")
        .expect("the package declares controls");
    let mechanism = format!("    mechanism: check:{rule}\n");
    let blocks: Vec<&str> = taxonomy[at..]
        .split("\n\n")
        .filter(|block| block.contains(&mechanism))
        .collect();
    assert_eq!(blocks.len(), 1, "one control names `{rule}`: {blocks:?}");
    blocks[0]
}

/// The posture a merge meets is part of what the package promises, and the
/// register counts postures without naming the control, so a control moved
/// from `blocking` to `advisory` changed no line the case above reads (the
/// verifier's finding on #1212). This case reads each lifecycle control, and
/// each control that 4.14.0, 4.17.0 and 4.19.0 added, where the maintained package
/// declares it.
#[test]
fn each_lifecycle_control_declares_its_obligation_posture_and_promotion() {
    let source = common::repository().join("taxonomy-source/headwater-standard/taxonomy.yml");
    let taxonomy = std::fs::read_to_string(&source).expect("the maintained package reads");
    for (rule, obligation, posture, promotion) in LIFECYCLE
        .into_iter()
        .chain(BOUND_IN_4_14)
        .chain(BOUND_IN_4_17)
        .chain(BOUND_IN_4_19)
        .chain(BOUND_IN_4_20)
        .chain(BOUND_IN_4_26)
        .chain(BOUND_IN_4_28)
        .chain(BOUND_IN_4_29)
        .chain(BOUND_IN_4_30)
        .chain(BOUND_IN_4_31)
        .chain(BOUND_IN_5_1)
        .chain(BOUND_IN_5_2)
        .chain(BOUND_IN_5_4)
        .chain(BOUND_IN_5_11)
        .chain(BOUND_IN_5_12)
    {
        let control = control_of(&taxonomy, rule);
        for line in [
            format!("    discharges: [{obligation}]\n"),
            format!("    posture: {posture}\n"),
            format!("      {promotion}:\n"),
        ] {
            assert!(
                control.contains(&line),
                "the control of `{rule}` does not declare `{}`:\n{control}",
                line.trim()
            );
        }
    }
}
