// SPDX-License-Identifier: Apache-2.0
//! A projection output that still names a corpus root, read over a lock (#2842,
//! HW-DR-0207).
//!
//! `taxonomy resolve` fills `{root}` and `{root:<id>}` in every output. An
//! engine from before the fill wrote `{root}/INDEX.md` into the lock as text,
//! and `generate` then made a folder with that name. An upgrade resolves
//! nothing on its own, so the reader refuses such a lock and names the verb.

use headwater_generate::Projections;

fn read(output: &str) -> Result<Vec<String>, Vec<String>> {
    let source = format!(
        "kinds:\n  decision: {{}}\nshelves:\n  decisions: {{path: docs/decisions/**, kind: decision}}\nprojections:\n  - {{kind: shelf_index, for: [decisions], output: \"{output}\"}}\n"
    );
    let loaded = headwater_yaml::load(&source).expect("it loads");
    Projections::read(loaded.value.as_map().expect("a mapping"))
        .map(|read| read.declared.into_iter().map(|one| one.output).collect())
        .map_err(|errors| errors.into_iter().map(|error| error.message).collect())
}

#[test]
fn an_output_that_nothing_filled_is_refused_with_the_verb_that_fills_it() {
    for output in [
        "{root}/INDEX.md",
        "{root:planner}/INDEX.md",
        "{root:}/INDEX.md",
        "docs/{root}/INDEX.md",
        "{root}/INDEX",
    ] {
        let refused = read(output).expect_err(output);
        assert_eq!(refused.len(), 1, "{refused:?}");
        assert!(
            refused[0].starts_with(&format!("`projections.0.output` is `{output}`"))
                && refused[0].contains("`headwater taxonomy resolve`"),
            "{refused:?}"
        );
    }
    for output in ["docs/INDEX.md", "{shelf}/README.md"] {
        assert_eq!(read(output), Ok(vec![output.to_string()]));
    }
}
