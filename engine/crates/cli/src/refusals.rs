// SPDX-License-Identifier: Apache-2.0
//! What `taxonomy resolve` and `taxonomy validate` refuse before a lock is
//! written, because a later verb would refuse to read it, and what `check`
//! says about a lock that an older engine wrote before such a refusal. Moved
//! out of `main.rs` with the register's refusals (#2103), so the shell does
//! not grow.

use crate::paint::{paint, stderr_color, Role};

/// The heading `taxonomy resolve` prints over [`register_refusals`].
pub const REGISTER_REFUSED: &str = "the taxonomy declares an obligation or a control that \
                                    `headwater check` refuses, so no lock is written";

/// The heading `taxonomy resolve` prints over [`projection_refusals`].
pub const PROJECTION_REFUSED: &str = "the taxonomy declares a projection that `headwater \
                                      generate` refuses, so no lock is written";

/// The heading `taxonomy resolve` prints over [`linked_refusals`].
pub const LINKED_REFUSED: &str = "the taxonomy declares a path that leaves the repository \
                                  through a symbolic link, so no lock is written";

/// What `headwater json field` and `headwater json count` say on standard
/// error when the read reaches nothing. `wanted` is what the second word
/// reads for, as the sentence says it: `no scalar` for `field`.
///
/// The sentence names the path, and every way of reaching nothing is that one
/// sentence, because a caller that told them apart would act on the shape of
/// a message it did not write. One cause has a sentence of its own: an object
/// that holds half of a surrogate pair. That sentence moves neither the exit
/// status nor standard output, so a caller that reads the status still cannot
/// tell the states apart. A person who reads standard error learns which
/// escape to look for, where the other sentence named a path that the object
/// does hold (#2651).
pub fn json_reached_nothing(text: &str, path: &[String], wanted: &str) -> String {
    if let Some(escape) = headwater_yaml::json::unpaired_surrogate(text) {
        return format!(
            "the `{escape}` escape in the object on standard input is half of a surrogate pair, \
             so it stands for no character and the object was not read"
        );
    }
    let named = match path.is_empty() {
        true => ".".to_string(),
        false => path.join("."),
    };
    format!("`{named}` reaches {wanted} of the object on standard input")
}

/// Each shelf path and projection output of `taxonomy` that leads out of the
/// repository at `root` through a symbolic link, one line each, and empty
/// where none does. `headwater_lock::at` runs the same walk, so a lock that
/// `taxonomy resolve` writes is one the next verb reads (HW-DR-0141).
pub fn linked_refusals(root: &std::path::Path, taxonomy: &headwater_yaml::Mapping) -> Vec<String> {
    headwater_resolve::containment::linked_out(root, taxonomy)
        .into_iter()
        .map(|(key, path, found)| format!("`{key}` is `{path}`, {}", found.reason()))
        .collect()
}

/// The refusals of the obligations and controls, as `headwater check` reads
/// them from the lock, and empty where the register reads.
///
/// `headwater check` reads the register from the lock on every run, so a
/// declaration it refuses would stop every check of the corpus after the lock
/// was written. Reading it here refuses the lock instead. `spares: [existing]`
/// on a rule that does not read one document at a time is one such
/// declaration (#2103). Each line is the message alone, for the reason
/// [`projections_read`] gives.
pub fn register_refusals(taxonomy: &headwater_yaml::Mapping) -> Vec<String> {
    match headwater_check::Register::read(taxonomy) {
        Ok(_) => Vec::new(),
        Err(errors) => errors.into_iter().map(|error| error.message).collect(),
    }
}

/// The generator's reader of `projections`, as the gate every publish runs
/// over the taxonomy it would ship (#1743).
///
/// It takes each `DeclarationError`'s message and not its `Display`, which
/// puts a byte offset in front: in the widest set an offset can point into a
/// bundle file, so it would name a place the publisher cannot find.
pub fn projections_read(taxonomy: &headwater_yaml::Mapping) -> Result<(), Vec<String>> {
    headwater_generate::Projections::read(taxonomy)
        .map(|_| ())
        .map_err(|errors| errors.into_iter().map(|error| error.message).collect())
}

/// What `headwater check` writes on standard error where `headwater generate`
/// refuses the `projections` of the lock, and `None` where they read (#2548).
///
/// `taxonomy resolve` refuses to write such a lock, so one is here only where
/// an engine from before the refusal wrote it. Each line under the headline is
/// the line that `generate` prints, with its byte offset, because the offset
/// points into the lock that both verbs read. The headline is not the one
/// `generate` prints, which says that no run is possible: this run completed.
pub fn projections_of_lock(
    read: Result<headwater_generate::Projections, Vec<headwater_census::shelves::DeclarationError>>,
) -> Option<String> {
    let errors = read.err()?;
    let red = |text: &str| paint(Role::Error, text, stderr_color());
    let mut said = format!(
        "headwater: {}\n",
        red(
            "`headwater generate` refuses the projections of `.headwater/taxonomy.lock`, so \
             `headwater check --strict` fails. Run `headwater taxonomy resolve`, which writes \
             the lock again or names the source to change"
        )
    );
    for error in errors {
        said.push_str(&format!("  {}\n", red(&error.to_string())));
    }
    Some(said)
}

/// The generator's refusals of the resolved `projections`, each line prefixed
/// with the source that wrote the refused entry (#1758).
///
/// `taxonomy resolve` and `taxonomy validate` read this before they reach a
/// verdict, so neither writes or blesses a lock that `headwater generate` then
/// refuses. The reader counts the merged list, so `projections.<i>` is mapped
/// back to its author by [`headwater_resolve::Resolution::list_owners`]. A message that
/// carries no index, or an index the replay cannot answer, names every source
/// that wrote to the list, and never none. Empty where the reader accepts.
///
/// The writers are never empty where the reader refuses: a refusal needs a
/// `projections` list, and the list is there only because the base declared
/// it or an operation wrote it, and each of those is a writer.
pub fn projection_refusals(resolution: &headwater_resolve::Resolution) -> Vec<String> {
    let Err(messages) = projections_read(&resolution.taxonomy) else {
        return Vec::new();
    };
    let path = ["projections".to_string()];
    let owners = resolution.list_owners(&path);
    let writers = headwater_resolve::list_writers(&resolution.base, &resolution.operations, &path);
    let name = |index: usize| {
        resolution
            .sources
            .get(index)
            .cloned()
            .unwrap_or_else(|| "the resolved taxonomy".to_string())
    };
    let everyone = writers
        .iter()
        .map(|&index| name(index))
        .collect::<Vec<_>>()
        .join(", ");
    messages
        .into_iter()
        .map(|message| {
            let owner = projection_index(&message)
                .and_then(|at| owners.as_ref().and_then(|owners| owners.get(at)).copied());
            match owner {
                Some(source) => format!("{}: {message}", name(source)),
                None => format!("{everyone}: {message}"),
            }
        })
        .collect()
}

/// The `<i>` of the first `` `projections.<i> `` a message of the generator's
/// reader names, which counts the merged list.
fn projection_index(message: &str) -> Option<usize> {
    let (_, after) = message.split_once("`projections.")?;
    let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}
