---
id: HW-DR-0122
status: current
status_since: 2026-12-01
summary: "`comment-scan` reads a `#` comment in a shell, Python or YAML file, and `headwater new` writes `cited_in` onto such a file. The rule `relation.citation.undeclared` proposes the edge for a citation inside the declared `test_site` scope."
last_verified: 2026-12-01
title: "122 — comment-scan reads a citation in the comment syntax of its file, and a test_site scope says where to look"
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-5
relations:
  constrains:
    - HW-DR-0104
  governs:
    - engine/crates/graph/src/comments.rs
    - engine/crates/graph/src/anchors.rs
    - engine/crates/scaffold/src/lib.rs
    - engine/crates/graph/src/scope.rs
    - engine/crates/check/src/citation.rs
---

# 122 — comment-scan reads a citation in the comment syntax of its file, and a test_site scope says where to look

## Context

[HW-DR-0104](0104-an-agent-writes-governs-traces-to-and-cited-in-through-the-verb-and-the-review-of-its-pull-request-is-the-acceptance.md) states one gap for `cited_in`. The `comment-scan` resolver read only a `//` or `/* */` comment. So a `#` comment in a shell script or a Python test did not count, and `headwater new` refused every file whose comments open with `#`.

[#2023](https://github.com/headwater-ai/headwater/issues/2023) states a second gap. A citation in a test file binds an edge that an author asserts. It never creates an edge. An adopter who cites a verification in a test file must also type the `cited_in` line by hand. The reported trial typed 122 links by hand.

The owner ruled on the two open questions of #2023 on 2026-12-01: "anchor scope + # now".

1. The scan covers the files that the existing `anchors.<kind>.scope` patterns name. No new key is added, and nothing walks the whole tree.
2. A `#` comment reader goes beside the `//` and `/* */` reader, so that a Python or shell test works from the start.

The owner also ruled that milestone order does not hold this work back.

## Decision

**`comment-scan` reads a file in the comment syntax of that file.** `headwater_graph::comments::Syntax` has two values. `Slash` reads `//` and `/* */` comments, as Rust, C and JavaScript write them. `Hash` reads `#` comments, as shell, Python, Ruby, Perl, R, YAML and TOML write them. `Syntax::of` decides the value from the path and the first line of the file:

- An extension decides first. The list of extensions that comment with `#` is `HASH_COMMENTED` in `comments.rs`, and it is compared without regard to case.
- A file with no extension is `Hash` when its first line opens with `#!`. The exception is a `#!` line that names a JavaScript runtime, such as `node`.
- Every other file is `Slash`. That is how the resolver read every file before this record.

**One classifier decides for the resolver and for the verb.** The list of extensions and the list of interpreters moved from the scaffolder into the graph crate. `CommentScan` and `headwater new` both call `Syntax::of`, so the verb and the check cannot disagree about which comment a file holds.

**What a `#` comment is.** A `#` opens a comment at the start of a line or after white space. It opens a comment only outside a `'…'` or `"…"` string on that line. So `${#x}` and `$#` in shell are not comments, and `"# X-VER-1"` in Python is not a comment. A `"""…"""` or `'''…'''` string can span lines, and the reader follows it. So a Python docstring is not a comment, and a citation in a docstring does not bind. The reader does not follow a shell here-document or a `'…'` string that continues on the next line. A `#` line inside one of these reads as a comment. The reader knows nothing about identifiers, and it gives one output line for each input line. So a later reader of markers can use it.

**`headwater new` writes `cited_in` onto a `#` file.** The report names the comment that the file still owes as "a `#` comment in it". It names a Rust comment for a `.rs` file and a `//` or `/* */` comment for every other file.

**A citation inside the declared scope creates an edge.** For an anchor kind whose resolver is `comment-scan`, and that declares a `pattern` and a `scope`, a check reads every file that the scope admits. A minted identifier that a comment in such a file cites, with no `cited_in` edge from its document onto that file, gets one advisory finding. The finding carries a patch, so `headwater check --fix` writes the edge. #2023 builds this rule in its second change. This record states the ruling that the rule implements.

**The scope binds as a walk of the source tree, and the rule names the relation from the taxonomy.** `comment-scan` binds a file only for the document that asserts the edge, so it binds no scope pattern on its own. Each verb therefore walks a `comment-scan` scope with the `source-tree` resolver, also `headwater taxonomy validate`, which registers no `comment-scan`. The rule `relation.citation.undeclared` takes the relation from the declarations, and it names no relation in code. Where exactly one relation admits the kind of the document and the anchor kind, the finding carries the patch. Where two or more admit the pair, the finding names each of them and carries no patch, because the author chooses the relation.

**The coverage readings do not count a `comment-scan` scope.** The two readings of scope coverage count `governance` edges only, and `cited_in` is of the family `evidence`. So no edge can cover a `test_site` scope. The two readings leave out every anchor kind whose resolver is `comment-scan`. A `test_site` scope says where to look for citations. It does not say that every file there owes an edge, because not every test proves a verification.

**This repository declares no `test_site` scope.** A scope of `engine/crates/*/tests/**` would raise 2 pairs, measured on 2026-12-01 at `8f13885d0`. Both pairs are test data in `engine/crates/cli/tests/observe.rs`, and neither is a proof. So 2 of 2 findings would be false, and this repository writes no scope.

## Consequences

The `#` reader moves 0 of the 5 `cited_in` bindings that this repository holds on 2026-12-01, because all 5 targets are `.rs` files. A file in the `Hash` list that held a `# // <identifier>` line still binds, because the `#` reader reads `// <identifier>` as the comment text.

The scaffolder's case table changes in two rows. A `cited_in` edge onto `corpus/code/probe.sh` and onto a script whose `#!` line names `python3` is now written, where #1629 refused it. `engine/crates/cli/tests/new_agent_edge.rs` adds the comment that the report names and confirms that the check binds the edge.

The table of writers in HW-DR-0104 gains `headwater check --fix` as a writer of `cited_in` when the creating rule lands. The actor stays `agent`, because the finding is a proposal and the review of its pull request accepts it.

Three things reopen this record:

- A Python docstring that adopters use as the place for a citation. The reader then follows a docstring as a comment.
- A shell here-document or a string that continues on the next line that hides a false citation in practice. The reader then follows that string.
- A `test_site` scope in this repository whose findings are not mostly test data. This repository then declares the scope.
