---
name: headwater-authoring
description: Write or revise a governed document in this repository, of any kind its taxonomy declares. Use when asked to record a finding, file a decision, or add a document to the corpus, after a code change that can make a governing document false, and when `headwater new` refuses. It calls the engine for what the taxonomy decides and carries the judgment it leaves as hand entry.
---

# Headwater authoring

Every document in the corpus is typed by the taxonomy in `.headwater/taxonomy.lock`. The engine decides the placement, the identifier, the front matter and the section headings. What is left is judgment, and that is what this skill carries.

Nothing here restates a rule the engine holds. If a sentence below disagrees with the engine, the engine is right and this file is stale.

## Run the engine

`headwater` may not be on PATH. Run `command -v headwater`, and if it prints nothing, run `ls */target/*/headwater` to find this repository's own build. Call the engine by the path that prints in every `headwater` command of this skill. Never fall back to grep because the bare name failed.

## Never write a new document by hand

Run the verb:

    headwater new <kind> --title "<the title>" --drafted-by <your model identifier>

**An agent passes its own identifier, and a person passes nothing.** Without the option, the verb writes `drafted_by` from the git identity, which names the person whose checkout you run in. Copy the model identifier exactly as your harness states it, in lower case, such as `claude-opus-5-5`. Do not make one up. A session whose harness states no model passes the name of the tool, such as `codex`.

It writes the file, prints the origin of every value, and prints the relations the document may declare and this run did not. The kinds are the ones the lock declares. `headwater new` refuses a kind the lock does not declare, and its refusal names every kind the lock does declare.

The verb never overwrites. To change a title after the fact, edit the `title` facet and rename the file yourself, because no rule reads a shelf layout after a document is born.

**Every run that writes a document also appends one capture-cost reading, and that is why the verb matters beyond convenience.** The line goes to `.headwater/capture-cost.jsonl`, it holds counts and no prose, and it names no person and no agent. Git ignores that file unless the repository chose to commit it. Where `git status` lists the file, commit it with the document it names, because a reading whose document is not on the tree is reported as resolving to nothing. Where git ignores it, leave it, and never add it with `git add -f`. A document you write by any other route carries no reading at all, and `headwater capture` then reports a lower reach rather than the same one. A run that exits non-zero because the reading did not land prints the line to append by hand.

## What the run leaves you, and how to fill each one

The verb marks a field `hand entry` when no declaration determines it. Read its report rather than this list — the report is derived from the lock and this paragraph is not.

**The summary is the scent facet, and it is the highest-value sentence in the document.** Routing serves it as a pointer with no other cue, so it competes against the other documents on its shelf. Grade it against the shelf siblings: a summary that shares no discriminating term with them cannot separate them, and a summary that rephrases the title carries nothing the path did not. Write the finding, not the topic. `A shelf layout is read by the scaffolder and by nothing else` separates. `About shelf layouts` does not.

**The body under each required heading.** The headings come from the kind's section contract and the prose does not. Open a sibling of the same kind to see what one says under each heading, and write what this document adds.

**The provenance block.** The verb writes `warrant: asserted`, because nobody has accepted the new document, and `drafted_by` when it has one. Add any other member by hand, in the shape a sibling on the same shelf uses. An `accepted_by` that you add pairs only with `warrant: accepted`. These checks read the block:
- `provenance.shape.invalid` refuses a block that is not a mapping, a member outside the seven that the engine permits, and a member of the wrong kind. So a misspelled `warant:` key stops a strict run.
- `warrant.value.not_permitted` refuses a warrant outside the four values the engine permits.
- `warrant.acceptance.unpaired` refuses an `accepted_by` that the warrant does not pair with.
- `warrant.acceptance.at_initial` warns when a document says `warrant: accepted` and stands at the initial state of its regime. It writes no patch. A hand edit to `accepted` on such a document gets this warning, and the remedy is to set the state that the document will hold once it merges.
- `warrant.promoted` counts each move from `asserted` to `accepted` in one change and reports the count. It reads a change only, so a run over the whole corpus skips it.
- `warrant.evidence.unsupported` warns when a document claims `evidence_basis: evidenced` and rests that claim on a document whose warrant is `asserted`. It writes no patch.
- `warrant.evidence.absent` warns when a document claims `evidence_basis: evidenced` and no resolving edge of the evidence family reaches it at the end that makes the claim. A link in the prose is not an edge. It writes no patch. Declare the edge to the evidence, write `reconstructed` with its sources, or write `unevidenced`.
- `provenance.member.missing` refuses `evidence_basis: reconstructed` with no `reconstructed_from`, and a document with no `evidence_basis` where its kind declares `provenance: {require: [evidence_basis]}`. `headwater new` writes neither member, because only you know the answer. Copy the sources from what the document already says, and never infer them.

**Write `accepted_by` and `warrant: accepted` on a document you draft only where a named human reviews the pull request before the merge.** The merge is the acceptance, so a stamp on a branch is a proposal that the reviewer accepts with the rest of the change. Where no person will read the document before it merges, for example in a run that merges its own pull request, keep `warrant: asserted` and write no `accepted_by`. An agent that rewrites the body of a document whose `warrant` is `accepted` sets `warrant: asserted` and removes `accepted_by` in the same change, because an acceptance covers the text that the person read. A dated note added below that text, which changes none of it, keeps the acceptance.

**The `status` line opens at the initial state of the kind's regime, and a settled document leaves it before you propose it.** `headwater new` writes the initial state, because a regime opens there. When the conversation has settled the decision, propose the document at the kind's first settled state, for example `current`, and not at `draft`. Keep the initial state only where you ask a reader to comment and not to rely on the document. Follow this rule unless the repository states its own rule, for example in its overlay.

## When a code change made a document false

Correct the document in the change that made it false. The next reader trusts the document, and you know what changed.

1. Read the whole document against the code as it is now. One change can make more than one sentence false, such as a count, a total or an example that depends on the value you changed. The summary is one of the sentences to read.
2. Change the false sentences and nothing else. State what the code does now, and do not tell the history of the change.
3. Set the freshness date, such as `last_verified`, to today when you read the whole document. Where the warrant is `accepted`, follow the rule above for a body that an agent rewrites.
4. Do not rewrite a decision record, which is a document whose purpose is `rationale`. A change that departs from a decision needs a new decision that supersedes the old one, and stop rule 1 below says when you can write it.

A change that leaves each sentence true needs no edit, and a new date alone is not a reason for one.

## Relations

**Don't reconstruct the resolved relation set by hand.** A package, its bundles and the overlay (the file or the block that the `overlay:` key of `.headwater/taxonomy.yml` names) are unresolved layers, and a search scoped to one misses what the engine actually resolves: a relation declared once in the package is never repeated in a bundle. `headwater new <kind> --title "…"` already prints the resolved relations the document may declare, and `headwater explain <path>` reports the same for a document that already exists. Read one of those before you search the taxonomy sources.

The verb writes an edge only where the taxonomy declares `created_by: scaffold` or `created_by: agent` on the relation. Pass it as `--relates <relation>=<target>`, where the target is an identifier, or a path or pattern for a relation that admits an anchor. Where reciprocity is required and the new document opens at its initial state, the far half is owed, so the verb leaves the target alone and names the half in its report. After you promote the document, `headwater check --fix` writes it. Where the new document opens at a later state, the verb writes the far half at once. The verb writes no far half of a symmetric relation, and it sets no state on a target such as the one `supersedes` names. `headwater check --fix` writes that state once the new document leaves its initial state. Until then, `lifecycle.state.set_after_initial` warns against the new document, and that warning tells you that the supersession is still pending.

A relation that declares `created_by: author` is yours to type into the front matter. When the body you write names another document's identifier, declare the relation to it as well: prose is not an edge, and `relation.mention.undeclared` names the relations the taxonomy offers for each identifier the body names and the front matter does not. Two facts are worth knowing before you write an `agent` edge.

**A code-path anchor reaches every entry a pattern admits, and a bare path still reaches only itself.** Its raw value is a pattern over the tree, or a YAML sequence of patterns for one anchor over several files. So a document that governs a directory of forty files can propose one pattern instead of forty edges. Nothing forces an existing hand-typed edge to change: propose a pattern where it earns its keep, and say how many entries it reaches. The verb binds a target through the resolvers `headwater check` uses and prints how many entries it reaches. A pattern that matches no entry is refused, and nothing is written. The one exception is a `governs` pattern that opens with `{consumer}/`. It is for the repositories that read this corpus, so the verb accepts it when it matches nothing here.

**An `agent` edge is a proposal, and the review of the pull request that carries it is the acceptance.** So an edge of yours reaches the main branch only through a pull request a person reviews. An anchor that binds only where the target cites the new document, such as one that the `comment-scan` resolver reads, binds once a comment in the file cites the new identifier. The comment is a `#` comment in a file that comments with `#`, such as a shell script or a Python module, and a `//` or `/* */` comment in every other file. The verb names that comment in its report.

## The stop rules

These are the behaviors that pressure to be helpful breaks first, so they are stop conditions rather than preferences.

1. **No decision record with no evidence.** A ruling that the person states in the conversation is evidence for the record. Record who ruled and when, in the provenance or the rationale as the kind's facets and sections allow, and continue. Halt and ask only when neither the conversation nor a work item, commit, discussion or measurement supports the decision. Where the human confirms that none exists, record the document as unevidenced. A fabricated rationale is worse than an admitted absence, because somebody will cite it.
2. **No hand edit to a generated file.** Change the source and run `headwater generate`.
3. **No new shelf, kind or facet invented in place.** That is a taxonomy change, and the `headwater-taxonomy` skill owns it.
4. **No second copy of a fact that exists elsewhere.** Link to it. Where the target is hard to find, repair its summary.
5. **No self-acceptance.** Self-acceptance is a document that reaches the default branch with no human review between the draft and the merge. You may write `accepted_by` on a document you draft, and set its warrant to `accepted`, where the document goes into a pull request that a named human reviews before the merge. Where no human will read the document before the merge, mark it `asserted` and write no `accepted_by`.

## A refusal is a declaration to add, and never a retry

`headwater new` decides everything before it writes anything, and it carries twenty-three refusals: nineteen from the decision, and four from the write, which puts every file on the tree or none of them. Two of the nineteen are the taxonomy telling you that a declaration is missing.

`Unnameable` means the kind names no identifier scheme and a relation may name a document of it, so the document would be neither end of any edge. Its message prints the two overlay lines that declare a scheme for the kind. `FacetUndeterminable` means a required facet declares a closed value set, an integer or a date that no role determines, and a prompt in that field is a value the checks refuse.

Neither is worked around. Hand both to the `headwater-taxonomy` skill, which owns the declaration. The one exception is a closed facet whose value is the author's to choose: pass `--facet <name>=<value>`, after you read what each value means.

## Finish with the engine

    headwater check

Errors must reach zero before a commit. `headwater check --fix` writes the corrections the engine derives without judgment — a British spelling, a contraction whose expansion is one word, a retired term that names a replacement, and a missing reciprocal half — and it leaves every finding whose remedy is a rewrite. Read the diff.

**An edit to a document that a probe reads moves no committed result.** A result pins only what its transcript read, so it keeps its bytes and every verdict. The next `headwater generate` names each result whose read set moved, and `headwater probe stale` names the results the edit reached. Neither one fails for it.
<!-- installed by headwater init --harness, digest sha256:d3ca3773dc5b2b445053b0128234885ef3f88e509000c548035ff57e299d94db -->
