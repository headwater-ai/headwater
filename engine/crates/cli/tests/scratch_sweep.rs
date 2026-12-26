// SPDX-License-Identifier: Apache-2.0
//! What holds the sweep that removes the scratch directories of a killed run.
//!
//! A scratch root removes itself when it is dropped, and a killed test
//! process drops nothing. `common::scratch_base` and `common::outside_base`
//! therefore sweep, once for each test process, the directories that name a
//! dead process. These cases hold what that sweep may take and what it must
//! leave, with the liveness of a process and the age of a directory supplied
//! by the case, so that no case depends on the processes of the host.

use crate::common;

use std::path::{Path, PathBuf};

use common::{orphans, owner};

/// A directory of this case alone, removed when it is dropped.
struct Base(PathBuf);

impl Base {
    fn made(label: &str) -> Base {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-scratch-sweep-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the base is made");
        Base(at)
    }

    fn dir(&self, name: &str) -> PathBuf {
        let at = self.0.join(name);
        std::fs::create_dir_all(&at).expect("the directory is made");
        at
    }
}

impl Drop for Base {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn the_owner_of_a_scratch_directory_is_the_process_its_name_carries() {
    assert_eq!(
        owner("headwater-cli-root-4242-pinned-taxonomy.yml"),
        Some(4242)
    );
    assert_eq!(
        owner("headwater-cli-merge-provocation-3342237-arms-d-e-f"),
        Some(3_342_237)
    );
    assert_eq!(owner("headwater-first-run-77-other-pin"), Some(77));
    assert_eq!(owner("headwater-first-run-unit-78"), Some(78));
    // The first number is the process, and a number in the label is not.
    assert_eq!(owner("headwater-cli-root-12-case-9"), Some(12));

    // A name no test target makes is nobody's, so it is never a candidate.
    assert_eq!(owner("headwater-cli-root"), None);
    assert_eq!(owner("headwater-install.4242"), None);
    assert_eq!(owner("oracle-fixtures-4242-a"), None);
    assert_eq!(owner("my-headwater-cli-root-4242-a"), None);
    assert_eq!(owner("headwater-cli-root-99999999999999999999-a"), None);
}

#[test]
fn only_a_settled_directory_of_a_dead_process_is_an_orphan() {
    let base = Base::made("orphans");
    let dead = base.dir("headwater-cli-root-100-a");
    let dead_first_run = base.dir("headwater-first-run-100-b");
    let live = base.dir("headwater-cli-root-200-a");
    let fresh = base.dir("headwater-cli-root-300-a");
    let foreign = base.dir("oracle-fixtures-100-a");
    let file = base.0.join("headwater-cli-root-100-file");
    std::fs::write(&file, "").expect("the file writes");

    let alive = |pid: u32| pid == 200;
    let settled = |path: &Path| path != fresh;
    assert_eq!(
        orphans(&base.0, &alive, &settled),
        vec![dead.clone(), dead_first_run.clone()],
        "the directory of a live process, a fresh directory, a foreign name and a file all stay"
    );

    // Nothing is dead, so nothing is taken. Drop the liveness test and this fails.
    assert_eq!(
        orphans(&base.0, &|_| true, &|_| true),
        Vec::<PathBuf>::new()
    );
    // Nothing is settled, so nothing is taken. Drop the age floor and this fails.
    assert_eq!(
        orphans(&base.0, &|_| false, &|_| false),
        Vec::<PathBuf>::new()
    );
    // Everything is dead and settled, and the foreign name and the file still stay.
    assert_eq!(
        orphans(&base.0, &|_| false, &|_| true),
        vec![dead, live, fresh, dead_first_run]
    );
    assert!(foreign.is_dir() && file.is_file());
}

#[cfg(unix)]
#[test]
fn a_link_that_carries_the_name_of_a_dead_process_is_no_orphan() {
    let base = Base::made("link");
    let target = base.dir("kept");
    let link = base.0.join("headwater-cli-root-100-link");
    std::os::unix::fs::symlink(&target, &link).expect("the link is made");
    assert_eq!(
        orphans(&base.0, &|_| false, &|_| true),
        Vec::<PathBuf>::new(),
        "a link is not followed, so what it points at is never removed"
    );
}

#[test]
fn a_base_that_is_not_there_holds_no_orphan() {
    let base = Base::made("absent");
    assert_eq!(
        orphans(&base.0.join("absent"), &|_| false, &|_| true),
        Vec::<PathBuf>::new()
    );
}

/// The sweep runs when a target asks for a base, and it leaves the directory
/// of this live process and a directory made a moment ago.
#[test]
fn asking_for_a_base_keeps_the_directories_of_this_process() {
    let base = Base::made("live");
    let mine = base.dir("inner");
    let _ = common::scratch_base();
    assert!(base.0.is_dir() && mine.is_dir());
}

/// Two roots that one label names are two directories, and the second leaves
/// the first in place.
///
/// Every file of `tests/` is a module of one executable (#2637), so every
/// case of the crate is a thread of one process. Two files that pass one
/// label would share a name keyed on the process and the label alone, and
/// the second root removes what is there before it writes. The name
/// therefore carries a count of the calls in this process. The case needs no
/// thread and no timing: it fails whenever the second call returns the name
/// of the first.
#[test]
fn two_roots_that_one_label_names_are_two_directories() {
    let first = common::Root::new("one-label");
    let marker = first.at.join("marker-of-the-first-root");
    std::fs::write(&marker, "first").expect("the marker writes");
    let second = common::Root::new("one-label");
    assert_ne!(
        first.at, second.at,
        "the second root took the name of the first"
    );
    assert!(
        marker.is_file(),
        "the second root removed the first while it was held"
    );
    assert!(second.at.is_dir() && !second.at.join("marker-of-the-first-root").exists());
    // The sweep still reads the process from the name, because the count
    // comes after it.
    for root in [&first, &second] {
        let name = root.at.file_name().and_then(|name| name.to_str());
        assert_eq!(name.and_then(owner), Some(std::process::id()));
    }
}
