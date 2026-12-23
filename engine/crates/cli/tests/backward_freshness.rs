// SPDX-License-Identifier: Apache-2.0
//! `check --fix --change` over a document whose `last_verified` moved
//! backward (#2530).
//!
//! # The defect this target exists for
//!
//! `headwater change <base-rev>` with a base that is ahead of the working
//! tree writes a `prior` line for every file that only the base changed. For
//! a document whose `last_verified` the base moved forward, the prior version
//! then reads a later date than the tree does. Before #2530 any difference in
//! the facet counted as a re-reading, so `check --fix --change` wrote a first
//! digest on every bare `governs` entry of a document that nobody re-read.
//!
//! # Why these cases drive the binary
//!
//! The claim is about bytes on disk after the verb ran: four documents the
//! change names in `verified` lines are stamped, and the fifth is byte for
//! byte what it was. A case that called the rule would show a missing patch
//! and not that the file is unwritten.

use crate::common;

use common::Root;

/// The four documents the change states it re-read.
const NAMED: [&str; 4] = ["one", "two", "three", "four"];
/// The document that only the base changed.
const FIFTH: &str = "docs/interfaces/fifth.md";

/// An interface contract `slug` verified on `last_verified`, with `entries`
/// written verbatim under `governs:`.
fn contract(slug: &str, last_verified: &str, entries: &str) -> String {
    format!(
        "---\nid: HW-IFACE-{slug}\nstatus: current\nstatus_since: 2026-11-23\n\
         summary: \"A fixture contract that governs a tool.\"\n\
         last_verified: {last_verified}\ntitle: \"{slug}\"\nrelations:\n  governs:\n\
         {entries}---\n\n# {slug}\n\nA fixture contract for #2530.\n"
    )
}

fn path(slug: &str) -> String {
    format!("docs/interfaces/{slug}.md")
}

/// The entries of the fifth document: two bare entries, as HW-DR-0074 had
/// five.
const FIFTH_ENTRIES: &str = "    - tools/fifth.sh\n    - tools/shared.sh\n";

/// A scratch root with the four named contracts, each with one bare entry,
/// and the fifth with two, all verified on 2026-11-23.
fn corpus(label: &str) -> Root {
    Root::shaped(label, |at| {
        std::fs::create_dir_all(at.join("docs/interfaces")).expect("the shelf is made");
        std::fs::create_dir_all(at.join("tools")).expect("the tools directory is made");
        for slug in NAMED {
            std::fs::write(
                at.join(path(slug)),
                contract(slug, "2026-11-23", &format!("    - tools/{slug}.sh\n")),
            )
            .expect("the contract writes");
            std::fs::write(
                at.join(format!("tools/{slug}.sh")),
                format!("echo {slug}\n"),
            )
            .expect("the tool writes");
        }
        std::fs::write(
            at.join(FIFTH),
            contract("fifth", "2026-11-23", FIFTH_ENTRIES),
        )
        .expect("the contract writes");
        for name in ["fifth", "shared"] {
            std::fs::write(
                at.join(format!("tools/{name}.sh")),
                format!("echo {name}\n"),
            )
            .expect("the tool writes");
        }
    })
}

/// A manifest that names the four contracts in `verified` lines and carries
/// the fifth with a prior version verified on `prior_date`. It also carries
/// the two tools the fifth governs, so that a re-verified fifth would have
/// its targets named too.
fn manifest(root: &Root, prior_date: &str) -> String {
    let prior = root.at.join("prior-fifth.md");
    std::fs::write(&prior, contract("fifth", prior_date, FIFTH_ENTRIES))
        .expect("the prior version writes");
    let mut text = String::from("headwater change 1\n");
    text.push_str(&format!("prior\t{FIFTH}\t{}\n", prior.to_string_lossy()));
    for name in ["fifth", "shared"] {
        let before = root.at.join(format!("prior-{name}"));
        std::fs::write(&before, "echo before\n").expect("the prior tool writes");
        text.push_str(&format!(
            "prior\ttools/{name}.sh\t{}\n",
            before.to_string_lossy()
        ));
    }
    for slug in NAMED {
        text.push_str(&format!("verified\t{}\n", path(slug)));
    }
    let at = root.at.join("manifest");
    std::fs::write(&at, text).expect("the manifest writes");
    at.to_string_lossy().into_owned()
}

fn read(root: &Root, document: &str) -> String {
    std::fs::read_to_string(root.at.join(document)).expect("the contract reads")
}

/// The run read the prior version of the fifth document. Without this, a
/// prior version that did not parse states nothing, and the backward case
/// passes for a reason that is not the rule under test.
fn read_the_prior_version(ran: &common::Ran) {
    let flat = ran.out.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        flat.contains("1 with a prior version this run read"),
        "{flat}"
    );
}

/// The four named contracts each carry one stamp.
fn the_four_are_stamped(root: &Root) {
    for slug in NAMED {
        let text = read(root, &path(slug));
        assert_eq!(
            text.matches("verified_revision: sha256:").count(),
            1,
            "{slug}: {text}"
        );
    }
}

/// The decisive case end to end. The prior version of the fifth document
/// reads a later `last_verified` than the tree. The four are stamped and the
/// fifth is byte for byte what it was.
#[test]
fn a_document_whose_last_verified_moved_backward_is_left_byte_for_byte() {
    let root = corpus("backward");
    let before = read(&root, FIFTH);
    let manifest = manifest(&root, "2026-12-16");
    let fixed = root.run(&["check", "--fix", "--change", &manifest]);
    assert_eq!(fixed.code, Some(0), "{fixed:?}");
    read_the_prior_version(&fixed);
    the_four_are_stamped(&root);
    assert_eq!(read(&root, FIFTH), before, "the fifth document was written");
    assert!(
        !fixed.err.contains(FIFTH),
        "the run says it fixed the fifth document: {}",
        fixed.err
    );
}

/// The forward twin, so that the case above cannot pass because the fixture
/// never stamps the fifth: a prior version that reads an earlier date is a
/// re-reading, and both bare entries take a digest.
#[test]
fn a_document_whose_last_verified_moved_forward_is_stamped() {
    let root = corpus("forward");
    let manifest = manifest(&root, "2026-11-22");
    let fixed = root.run(&["check", "--fix", "--change", &manifest]);
    assert_eq!(fixed.code, Some(0), "{fixed:?}");
    read_the_prior_version(&fixed);
    the_four_are_stamped(&root);
    let text = read(&root, FIFTH);
    assert_eq!(
        text.matches("verified_revision: sha256:").count(),
        2,
        "{text}\n{fixed:?}"
    );
}

/// A cache that an earlier run of the same change warmed serves the same
/// verdict: the report run offers nothing on the fifth, and the fix run after
/// it leaves the file alone.
#[test]
fn a_warm_cache_leaves_the_backward_document_alone() {
    let root = corpus("warm");
    let before = read(&root, FIFTH);
    let manifest = manifest(&root, "2026-12-16");
    let reported = root.run(&["check", "--change", &manifest]);
    assert_eq!(reported.code, Some(0), "{reported:?}");
    assert!(
        !reported
            .out
            .lines()
            .any(|line| line.contains(FIFTH) && line.contains("relation.target.suspect")),
        "{}",
        reported.out
    );
    let fixed = root.run(&["check", "--fix", "--change", &manifest]);
    assert_eq!(fixed.code, Some(0), "{fixed:?}");
    read_the_prior_version(&fixed);
    the_four_are_stamped(&root);
    assert_eq!(read(&root, FIFTH), before, "the fifth document was written");
}
