// SPDX-License-Identifier: Apache-2.0
//! The adoption block of `headwater infer` and `headwater migrate`: the task
//! identifiers it declares, the next one to mint, and the block a run writes
//! back to the lock (#2434).
//!
//! Every function here is pure and prints nothing. The verbs in `main.rs`
//! print what these return.

/// What a run says it carried, counted in tasks rather than in pairs.
///
/// A task is the unit a person owns and dates, so the count that says the
/// authored block survived is the count of those.
pub fn carried(payload: &headwater_yaml::Mapping) -> String {
    let tasks = payload
        .get("tasks")
        .and_then(|node| node.value.as_seq())
        .map(|items| items.len())
        .unwrap_or_default();
    format!(
        "carried the adoption block through, {tasks} task{}",
        if tasks == 1 { "" } else { "s" }
    )
}

/// The task identifiers an authored block declares, as written.
///
/// Read off the block rather than through [`headwater_check::adoption::read`],
/// which refuses a task it cannot parse. A refused task still occupies its
/// identifier, and a run that minted over it would write a lock naming one task
/// twice — which is the defect this function exists to stop, one layer down.
pub fn claimed(block: Option<&headwater_yaml::Mapping>) -> Vec<String> {
    block
        .and_then(|block| block.get("tasks"))
        .and_then(|node| node.value.as_seq())
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.value.as_map())
                .filter_map(|task| task.get("id"))
                .filter_map(|node| node.value.as_scalar())
                .map(|scalar| scalar.text.clone())
                .collect()
        })
        .unwrap_or_default()
}

/// How many tasks an authored block declares, whatever state each one is in.
///
/// The count a write reports as carried, and the count [`carried`] renders. A
/// task that fails to parse is one of these and is not one of [`claimed`].
pub fn standing(block: Option<&headwater_yaml::Mapping>) -> usize {
    block
        .and_then(|block| block.get("tasks"))
        .and_then(|node| node.value.as_seq())
        .map(|items| items.len())
        .unwrap_or_default()
}

/// The next `AD-` identifier no name in `taken` holds, added to `taken`.
///
/// One function, called by the run that prints a proposal and by the run that
/// writes one, which is what makes #249's fourth clause true by construction
/// rather than by two implementations agreeing.
pub fn mint(taken: &mut Vec<String>) -> String {
    let mut counter = 1;
    loop {
        let id = format!("AD-{counter}");
        if !taken.iter().any(|held| held == &id) {
            taken.push(id.clone());
            return id;
        }
        counter += 1;
    }
}

/// The declared block with this run's tasks added to it.
///
/// The declared items are carried as they were loaded rather than re-rendered
/// from a reading of them, so a key this engine does not know about survives a
/// merge. Where there is no block, the fresh payload is the whole of it.
///
/// The error is the state where a merge is not possible: a block that declares
/// no `tasks` sequence. It is returned rather than resolved by replacing the
/// block, because replacing it is the defect.
pub fn merged(
    declared: Option<&headwater_yaml::Mapping>,
    fresh: &headwater_yaml::Mapping,
) -> Result<headwater_yaml::Mapping, String> {
    let Some(declared) = declared else {
        return Ok(fresh.clone());
    };
    let Some(entry) = declared.entry("tasks") else {
        return Err("it declares no `tasks` key".to_string());
    };
    let Some(standing) = entry.value.value.as_seq() else {
        return Err(format!(
            "its `tasks` is {} rather than a sequence",
            entry.value.value.kind_name()
        ));
    };
    let added = fresh
        .get("tasks")
        .and_then(|node| node.value.as_seq())
        .ok_or_else(|| "the payload this run built declares no `tasks` sequence".to_string())?;

    let mut items = standing.to_vec();
    items.extend(added.iter().cloned());
    let entries = declared
        .entries()
        .iter()
        .map(|entry| match entry.key.value == "tasks" {
            true => headwater_yaml::Entry {
                key: entry.key.clone(),
                value: headwater_yaml::Spanned::new(
                    headwater_yaml::Value::Seq(items.clone()),
                    entry.value.span,
                ),
            },
            false => entry.clone(),
        })
        .collect();
    Ok(headwater_yaml::Mapping::new(entries))
}

/// The declared block with `from` and `to` set to this run's measured values.
///
/// Unlike [`merged`], this never fails: `from` and `to` are set or replaced
/// unconditionally, this run states what is true now, and it does not need a
/// declared shape to add to. Every other entry — `tasks` above all — is
/// carried exactly as it was loaded, so a key this engine does not know about
/// survives. `from` and `to` are placed first, which is the order
/// [distribution and federation](../../../../docs/spec/distribution-and-federation.md#between-majors-the-corpus-is-legitimately-between-valid-states)
/// states them in.
///
/// # The one entry this adds rather than carries
///
/// A block that declares no `tasks` key at all gets an empty one. Carrying
/// through what is not there wrote a block naming `from` and `to` and nothing
/// else, and [`merged`] refuses exactly that block, so `headwater infer
/// --write` refused this verb's own output on every migration of a corpus with
/// no prior adoption block. That refusal protects an authored task list from
/// being replaced, and an absent key holds no owner, no expiry and no pair, so
/// adding an empty sequence discards nothing and leaves the guard standing. A
/// declared list, malformed or not, is carried and never rewritten.
pub fn migrated(
    declared: Option<&headwater_yaml::Mapping>,
    fresh: &headwater_yaml::Mapping,
) -> headwater_yaml::Mapping {
    let mut entries: Vec<headwater_yaml::Entry> = Vec::new();
    for key in ["from", "to"] {
        if let Some(entry) = fresh.entry(key) {
            entries.push(entry.clone());
        }
    }
    if let Some(declared) = declared {
        for entry in declared.entries() {
            if entry.key.value != "from" && entry.key.value != "to" {
                entries.push(entry.clone());
            }
        }
    }
    // The empty `tasks` sequence, taken from the fresh state only where the
    // declared block carried none. A block with a standing list keeps it
    // exactly as it was loaded, which is the line above; a block with no such
    // key — the one this verb wrote before, and the one an adopter has on a
    // first migration — gets an empty one. That is additive: no entry is
    // dropped, and the block [`merged`] refuses becomes one it can add to.
    if !entries.iter().any(|entry| entry.key.value == "tasks") {
        if let Some(entry) = fresh.entry("tasks") {
            entries.push(entry.clone());
        }
    }
    headwater_yaml::Mapping::new(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(text: &str) -> headwater_yaml::Mapping {
        headwater_yaml::load(text)
            .expect("the block loads")
            .value
            .as_map()
            .expect("the block is a mapping")
            .clone()
    }

    /// One task is singular and every other count is plural. Before #2434 no
    /// test read the plural, because every fixture carried one task.
    #[test]
    fn carried_counts_tasks_and_says_task_for_one() {
        let one = block("tasks:\n  - id: AD-1\n");
        let two = block("tasks:\n  - id: AD-1\n  - id: AD-2\n");
        assert_eq!(carried(&one), "carried the adoption block through, 1 task");
        assert_eq!(carried(&two), "carried the adoption block through, 2 tasks");
        assert_eq!(
            carried(&block("from: 1\n")),
            "carried the adoption block through, 0 tasks"
        );
    }

    /// A task with no `id` stands and is not claimed.
    #[test]
    fn standing_counts_a_task_that_claimed_does_not_name() {
        let declared = block("tasks:\n  - id: AD-1\n  - owner: nobody\n  - id: AD-3\n");
        assert_eq!(standing(Some(&declared)), 3);
        assert_eq!(claimed(Some(&declared)), ["AD-1", "AD-3"]);
        assert_eq!(standing(None), 0);
        assert!(claimed(None).is_empty());
    }

    /// The first free identifier, and the one after it once that one is taken.
    #[test]
    fn mint_takes_the_lowest_free_identifier() {
        let mut taken = vec!["AD-1".to_string(), "AD-3".to_string()];
        assert_eq!(mint(&mut taken), "AD-2");
        assert_eq!(mint(&mut taken), "AD-4");
        assert_eq!(taken, ["AD-1", "AD-3", "AD-2", "AD-4"]);
        assert_eq!(mint(&mut Vec::new()), "AD-1");
    }
}
