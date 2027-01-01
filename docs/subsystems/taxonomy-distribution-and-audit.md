---
id: HW-SPEC-taxonomy-distribution-and-audit
status: current
status_since: 2026-10-01
summary: "How three crates outside the checking loop fetch a published taxonomy, compare two taxonomies over one corpus, and measure a taxonomy against a corpus."
last_verified: 2026-10-01
title: "Taxonomy distribution and audit"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: measure+draft+revise
  evidence_basis: evidenced
relations:
  governs:
    - engine/crates/fetch/src/**
    - engine/crates/compat/src/**
    - engine/crates/audit/src/**
  traces_to:
    - HW-SPEC-engine-architecture
    - HW-SPEC-taxonomy-model
    - HW-SPEC-distribution-and-federation
    - HW-SPEC-check-layer
    - HW-IFACE-headwater-taxonomy
    - HW-DR-0075
    - HW-AC-0001
    - HW-OBL-0119
    - HW-OBL-0008
    - HW-OBL-0154
---

# Taxonomy distribution and audit

## Scope

This spec describes the inside of three crates under `engine/crates/`: `fetch`, `compat` and `audit`. They are one row of the subsystem table in [the engine architecture](../spec/engine-architecture.md#subsystems).

None of the three builds the lock. The [Taxonomy resolution](taxonomy-resolution.md) subsystem builds it. These crates move a taxonomy between repositories, or they measure a taxonomy against a corpus:

- `fetch` downloads a published taxonomy artifact for `headwater taxonomy vendor`, and the release index for `headwater releases`.
- `compat` compares two taxonomies over one corpus for `headwater taxonomy diff` and `headwater taxonomy migrate`.
- `audit` measures the taxonomy of the lock against the corpus for `headwater taxonomy audit`.

`headwater-cli` is the only crate that depends on any of the three. No crate of the checking loop links them, and no stage of [the pipeline](../spec/engine-architecture.md#pipeline) waits for them.

Other documents state what these verbs do, and this spec does not repeat them:

- [The `headwater taxonomy` contract](../interfaces/headwater-taxonomy.md#description) states what `taxonomy audit` reads and why it gates nothing. The `taxonomy vendor` paragraph of the same part states why one crate holds the network.
- [The taxonomy model](../spec/taxonomy-model.md#versioning-by-measured-compatibility) states the six dimensions of compatibility and the version bump that each result requires.
- [Distribution and federation](../spec/distribution-and-federation.md#consuming) states how a consumer vendors and fetches a package. Its [Upgrading](../spec/distribution-and-federation.md#upgrading) section states what `diff` and `migrate` report. Its [adoption store](../spec/distribution-and-federation.md#what-the-adoption-store-records-and-what-it-refuses-to) section states what one reading holds.
- The [`headwater taxonomy`](../interfaces/headwater-taxonomy.md) contract states the commands, their flags and their exit codes.
- [HW-DR-0075](../decisions/0075-the-vendor-verb-may-take-a-location-and-the-fetch-lives-only-in-a-crate-the-checking-loop-never-links.md) rules that the fetch lives in a crate that the checking loop never links. [HW-AC-0001](../acceptance-criteria/0001-no-engine-source-outside-the-fetch-crate-names-a-network-api-and-no-crate-of-the-checking-loop-reaches-a-network-package.md) is the criterion that holds it.

The public Rust API of each crate is not in this spec ([HW-DR-0098](../decisions/0098-an-engine-subsystem-is-described-by-a-technical-design-spec-on-a-shelf-of-its-own-and-its-behavior-stays-where-it-is-already-written.md)). The doc comments of the crates state it.

## Design

### Why the three crates are one subsystem

The three crates share one boundary. Each one is a consumer of finished phases, and no phase consumes it. `fetch` gives a directory to `headwater_resolve::package::vendor`. `compat` and `audit` read the census, the graph, a check `Run` and a generate `Plan` that other crates already built. The only `Cargo.toml` that names `headwater-fetch`, `headwater-compat` or `headwater-audit` as a dependency is the one of `headwater-cli`.

So a change to one of these crates cannot change a verdict of `headwater check`. A change to the census, the graph or the check layer can change what these crates report. These crates read those phases and never compute them again.

### `fetch`: the one crate that opens a socket

`fetch` takes the URL of a published artifact zip and gives back a `Fetched`, which is a directory that holds the unpacked artifact. It checks nothing about the bytes. The digest check stays in `headwater_resolve::package::vendor`, which reads the directory as it reads one that a person fetched by hand. So a fetched package and a hand-fetched package go through one check.

One gate, `allowed`, decides where a request can go. The gate reads the first request and each redirect again. An https fetch stays on https for every hop. Plain http goes only to a loopback host, and never through a proxy. So a redirect cannot change an https fetch to plain http, and it cannot send plain http to a different machine. The client follows no redirect itself. `follow` reads each hop and refuses a fetch after `MAX_REDIRECTS` redirects, before it sends the next request.

An https request uses the proxy that the first of `ALL_PROXY`, `HTTPS_PROXY` and `HTTP_PROXY` names, unless `NO_PROXY` excludes the host. TLS still authenticates the named host through the tunnel.

One rule decides whether a request carries the credential of the environment. `credential.rs` holds it, and [HW-DR-0184](../decisions/0184-the-vendor-credential-and-the-origin-that-may-receive-it-both-come-from-the-environment-and-only-the-first-request-carries-it.md) is the ruling. The first request carries the credential where its origin is equal to the bound origin. No redirected request carries it. The fetch parses each address once, compares the origin of the parsed value, and gives the same value to the client. So the comparison and the connection cannot read one address in two ways. An address that does not parse, or whose port is not a number, is refused before a request goes to it, on each hop. The header is on the one request and never on the client. `headwater-cli` reads the environment and gives the values to this crate, and the crate reads no variable of its own.

`shown` gives the form of an address that a message can print. It leaves out the user information, the query and the fragment. It prints each control character and each of the twelve bidirectional formatting characters as an escape, such as `\u{202e}`. It prints the line separator U+2028 and the paragraph separator U+2029 in the same way. A terminal obeys the raw character and only prints the escape. Each message of the crate prints an address through it, and `Fetched::source` gives the same form to the caller.

Two bounds stop a silent server from holding the verb forever. `CONNECT_TIMEOUT` (10 s) bounds the time that one connection takes to open. `TOTAL_TIMEOUT` (30 s) bounds the whole fetch, from the first request through each redirect to the last byte of the body. The fetch takes one deadline when it starts and gives each request the time that remains, so eleven hops cannot take eleven times the bound. Past either bound, the fetch refuses with a sentence that names the location and the bound, and the verb exits 1.

Two caps stop a wrong URL from filling the disk. `LIMIT` caps the bytes that the fetch reads. `UNPACKED_LIMIT` caps the bytes that the unpack writes. The unpack reads the sizes that the archive declares first, as a fast refusal. It then counts the bytes that it writes, because a deflate member can decompress past its declared size. The cap on the bytes written is exact, so the unpack writes at most `UNPACKED_LIMIT` bytes. To find a member that goes past the cap, it reads one more byte into memory and not to the disk. `UNPACKED_MEMBERS` caps the number of members, directory entries included, and the unpack refuses an archive that holds more before it writes a member. The unpack also refuses a member whose name goes out of the directory, and a symbolic link.

`fetch_bytes` reads a small body and returns its bytes. [`headwater releases`](../interfaces/headwater-releases.md) reads the release index through it, and [HW-DR-0187](../decisions/0187-a-second-verb-may-read-a-location-and-the-release-index-is-the-one-thing-it-reads.md) is the ruling. It shares `body_within` with the fetch of a zip, so the gate, the redirect cap and the two time bounds are the same. It takes no credential, it unpacks nothing and it writes no file. `TEXT_LIMIT` (4 MiB) caps the body. `ureq` refuses a body that reaches the limit it is given, so `fetch_bytes` gives it one byte more than the cap.

`scratch` makes a new directory for each fetch of a zip. `fetch_bytes` makes no directory and does not sweep. Its name carries the process id, the time and a counter, because `cargo test` runs its cases as threads of one process. The directory holds the artifact in an `artifact` directory and a `.lock` file beside it, which the fetch locks while the directory lives. The fetch locks the file under the name `.lock.new` and then renames it, so a sweep never meets a `.lock` that its fetch does not hold yet. `Fetched` removes the directory when it drops, and a refused unpack drops it too. The first attempt keeps the lock, because on Windows a sweep that removes the same directory makes the removal fail. When a different process holds a file of the directory, the drop tries again for one second. Then it gives up and prints nothing.

A signal that stops the process during the unpack skips that drop and leaves the directory. The operating system releases the lock of a process that stops, so `sweep` removes such a directory at the start of the next fetch. It removes each `headwater-fetch-*` directory whose lock it can take. It does not follow a link of that name, because a fetch never makes one and the link can point to files of the user. It keeps a directory whose lock a live fetch holds. It also removes a directory that holds an `artifact` directory and no `.lock`. No live fetch has that state, because a fetch makes `artifact` only after its lock has its name. A removal that stopped part way can leave it. A sweep keeps a directory with neither of the two, because a fetch that has not locked its directory yet looks the same. So a removal that stops at its last step can leave an empty directory. A sweep removes the whole directory in one call, and not the artifact first as the drop does. Another user of a shared temporary directory can put a link in the place of the directory after the sweep reads it. The one call removes at most that link, and never anything behind it. When it stops after the `.lock` file, the next sweep removes the rest. A sweep ignores its own errors, because a cleanup must never stop a vendor. A `vendor` from a directory does not fetch, so it does not sweep.

`headwater-cli` puts `headwater-fetch` behind its `fetch` feature, which is on by default. A binary built without that feature opens no socket.

### `compat`: the comparison and nothing else

`compat` compares two readings of one corpus, one under each taxonomy. Each input is a finished phase that the caller runs twice:

| dimension | the input it compares |
|---|---|
| `classification` | the census |
| `instance_validity`, `consequence` | the check `Run` |
| `projection` | the generate `Plan` |
| `identifier` | the graph |
| `addressability` | the founding records of each resolution |

The corpus is the same tree in both runs, so a difference comes from the taxonomy. A dimension that computed a kind or a verdict again would report on a reading that no run made.

No dimension reads a file digest, a manifest, a description or a declaration order. Two publishes of an unchanged package differ in such trivia. A report that reads bytes reports each release as a change, and then a reader cannot tell it from a report that does not work. So a taxonomy that resolves to different text and gives the same corpus reading is compatible on all six dimensions.

`Outcome` has three arms: `Preserved`, `Broken` and `NotMeasured`. Every caller builds `Broken` through `Outcome::over`, which gives `Preserved` for an empty list of breaks. A candidate taxonomy that does not resolve gives no census, no run, no plan and no graph. `Measured::against_nothing` then sets each dimension that has no input to `NotMeasured`, with the reason. `headwater-cli` also builds `NotMeasured` itself for two dimensions. It does so for `addressability` when no refusal names an overlay address, and for `projection` when a plan does not read. Each arm carries its reason, so a dimension that did not run never reads as preserved.

`Report` carries the package, the two versions, the `Base` and the six dimensions. `Base` has three states, `Same`, `Moved` and `Unresolved`, because a candidate that did not resolve has no text to compare. `Bump` has three states too. `Major` means a dimension is broken. `NoMajor` means every dimension ran and none is broken. `Undecided` means that not every dimension ran. The six dimensions ask what a change did to a corpus, so they cannot decide between a minor and a patch version.

A `Caveat` is a fact about one comparison that the run cannot settle. It is never a refusal, because the run reaches both arms on correct input. `SourcesMoved` names the sources that the lock records whose bytes on disk changed. The ordinary publisher edits the package source in place, so a refusal there would refuse the ordinary case. `FoundingOutsideTheDigest` is a `Base::Same` beside a broken `addressability`. The founding record is the one reading of the previous side that the lock digest does not cover, so the run prints both facts.

`migrate.rs` answers where in the corpus the value of one migration step is. It gives one `Site` for each document that a step names, in one of three arms:

- `Front` is a front matter key that holds the value. A writer changes that value and nothing else.
- `Placement` is a document whose shelf carries the kind. No byte of the document holds the kind, so the remedy is to move the file. The arm carries the shelf, so a report says why it writes nothing.
- `Overlay` is one operation of the adopter's overlay that addresses the path of the step. The overlay is a file, or a block of `.headwater/taxonomy.yml`. The census reads neither one as a document, so `sites` reads the overlay beside the census.

`transition` reads the two versions of the lock header and the artifact, and of two readable versions it accepts only one that is strictly greater. A version that does not parse is not its refusal. The range reader of the payload refuses the same string and names the file to edit. The lock digest does not cover the header, so this is the one place that holds the version pair. It is not a currency check. `taxonomy migrate` runs in a tree where the candidate already replaced the source of the lock, so `taxonomy resolve --check` would refuse every correct run.

`Plan` is what one run of `taxonomy migrate` would write and what it leaves to an author, as one value. `Plan::build` reads the sites of each step and the steps that the candidate still declares. `Plan::render` writes the text report, and `Plan::document` writes the `--json` document, so the two cannot state two migrations. The binary builds the moves of the writer from the sites in the plan. The plan holds `Site` values and no move, because this crate names no writer.

`payload.rs` accounts a migration payload against the corpus. It reads from the census the documents of this corpus that each step names. It puts them beside the documents that the measurement reports as not valid under the candidate. A step that names no document has two states. Nobody here uses the value, or this repository's overlay already removed it, and `Accounted::declared` tells the two apart. `stands` reads the candidate taxonomy, resolved under this repository's selection and overlays. A step whose old value that taxonomy still declares did not happen for this consumer. `STANDS` is the one sentence that both `diff` and `migrate` print for it.

### `audit`: a measurement that gates nothing

`take` makes one `Audit` from the census, the graph, the shape of the taxonomy, the relation declarations and the adoption `Series`. It opens no file. Two passes over one corpus can disagree, so a report that read the tree again would be a second account of it. The adoption series is a parameter for the same reason. Its inputs are a file and a run of the check layer, and the caller makes both.

A finding needs a declared input. The `Finding` type has two arms, and each one reads a declaration of the taxonomy:

- `Stale` reads `stale_after_days` on the facet in the `freshness` role. It is a relation with a half on a document past that window.
- `Ungoverned` reads a scope pattern that the taxonomy declares for an anchor kind. It is one pattern with at least one entry that no `governance` edge reaches, and it lists the entries. The reach test is per scope entry. An entry with a `reached_by` list counts only the edges from documents of a listed kind or a kind below one (#2459). The test is `headwater_graph::scope::governed`, the one function that `relation.scope.ungoverned` also calls, so the figure and the rule agree about each path (#1573). The scope readings take `Graph::scope` and nothing else. That field leaves out a scope on an anchor kind whose resolver is `comment-scan`, so the audit names no row for it ([HW-DR-0122](../decisions/0122-comment-scan-reads-a-citation-in-the-comment-syntax-of-its-file-and-a-test-site-scope-says-where-to-look.md)).

Every other reading is a distribution, printed with its population and with no verdict. Nothing declares how narrow a facet can be, or how low a capture rate can fall. A bar that this crate invented would be a verdict that no corpus declared. [HW-OBL-0119](../obligations/0119-an-audit-reading-carries-no-declared-bar-so-a-distribution-cannot-become-a-finding.md) holds that gap.

`Creators` holds the creator reading at the grain that [the `headwater taxonomy` contract](../interfaces/headwater-taxonomy.md#description) rules, one row for each relation. It walks the closed set `CREATORS` and not the values in use.

The freshness of an edge is the freshness of the document that carries its half. The facet in the `freshness` role records when somebody last verified the document, its front matter included. The report states the reading in those words, because no corpus keeps a verification record for each edge.

A reading that this verb does not take is a `Waiting`, with a list of `Need` values. Each `Need` has a `Supply` that the run evaluates against the corpus in front of it. `Supplied`, `Undeclared` and `Unauthored` are three arms, because a declaration and an authoring pass end different waits. Before 2026-08-15 these waits were string literals. One of them stated a fact about the corpus that had gone false, and the verb printed it. So a wait now ends when the corpus supplies what it waits on, and never when somebody edits a string.

The layout reading renders each file name again through `headwater_scaffold::render_layout`, which is the function that `headwater new` names a file with. `rendered` reads the three sources of a placeholder in the order of the scaffolder. They are the slug of the facet in the `name` role, a facet of the document, and the sequence of its identifier. A second renderer would measure adherence to a template that the scaffolder does not follow. When a placeholder has no value, `hole` states whether the absence is in the schema or in the corpus.

### The adoption store

`reading.rs` keeps the series of adoption readings in `STORE`, which is `.headwater/adoption.jsonl`. The store is not a document, and no rule reads it. Only `taxonomy audit --record` writes it.

A store is necessary because no crate of this engine walks git history. [The check layer](../spec/check-layer.md) gives a change to the engine as a named set of inputs, and never as a second tree. So a past day's tree is not an input of any run, and the series grows one reading for each invocation that records one. [HW-OBL-0008](../obligations/0008-an-adoption-payload-has-a-first-reading-and-no-elapsed-time.md) names this series as the instrument it needs.

One line holds one reading of one invocation, and never one task. A corpus that declares no payload records `tasks: []`, and that line is different from no line. A task entry holds the `state` that the check layer decided, and this crate does not compare `until` against the date a second time.

`append` adds a line and never changes one. It refuses a second reading at one lock digest and one date. So two audits of one tree at one date write the same bytes. The pair is the key because two taxonomies over one tree on one day are two measurements. `load` reads an absent store as an empty store. It names each line that it cannot read by its line number, and it counts that line nowhere.

### The text report

`render.rs` writes the audit as text. Each section states its population before it states a number. A creator that no relation declares and a rate over an empty population are written out in words, and never printed as a zero.

`render.rs` paints a token after it folds a line. `headwater_check::filled` measures a line in characters, and a color sequence is characters that use no column. So a token painted before the fold uses part of the line width that a terminal never shows. `painted_in_place` substitutes each painted token into the folded text.

## Invariants

A change to these crates must keep each of these. A test holds each one that names a test.

- **Only the binary reaches the crate that opens a socket** (`only_the_binary_reaches_the_crate_that_opens_a_socket` in `engine/crates/cli/tests/network_boundary.rs`). The test reads `engine/Cargo.lock`. It holds the crate graph, and it does not hold the call sites inside `headwater-cli`.
- **A fetch over loopback unpacks, follows a redirect and refuses what the gate refuses** (seven of the fifteen cases of `engine/crates/fetch/tests/loopback.rs`, and the forty-six unit cases of `engine/crates/fetch/src/lib.rs`). A redirect from loopback to plain http on a different host is refused before it is followed. A loopback host in capitals passes the gate. In the same case, no error of nine routes prints a query or a raw right-to-left override. A zip that unpacks past the bound is refused, and so is a zip that holds more members than the count.
- **A body fetch returns the bytes, goes through the same gate, and reads the cap and not one byte more** (the four unit cases of `engine/crates/fetch/src/lib.rs` that name a body fetch).
- **A fetch from a server that never answers ends inside its bound, and a killed fetch leaves nothing after the next one starts** (two of the ten cases of `engine/crates/cli/tests/vendor_fetch.rs`, and the seven unit cases of `engine/crates/fetch/src/lib.rs` that name #1971). A redirect to a silent path fails inside one bound. A sweep keeps a directory whose lock a live fetch holds.
- **The drop of a fetch removes its directory while other fetches sweep and while a file is held for a moment** (`a_directory_with_a_file_held_for_a_moment_is_gone_after_the_drop` in `engine/crates/fetch/tests/loopback.rs`, and `a_drop_removes_its_directory_while_other_fetches_sweep`, `a_drop_keeps_its_lock_until_the_artifact_is_gone` and `a_drop_that_gives_up_leaves_a_directory_the_next_sweep_removes` in `engine/crates/fetch/src/lib.rs`). The artifact goes first. When it cannot go, the `.lock` file stays, and the next sweep finds the directory.
- **A sweep finishes a removal that left the artifact with no `.lock`, whether the removal was of an earlier release or of a sweep** (`a_sweep_finishes_a_directory_that_an_earlier_removal_left_with_no_lock`, `a_sweep_that_stops_part_way_is_finished_by_the_next_sweep`, `a_sweep_keeps_a_directory_whose_lock_has_no_name_yet` and `a_sweep_keeps_a_directory_whose_lock_does_not_open` in `engine/crates/fetch/src/lib.rs`). The last two hold the directories that a sweep keeps.
- **A sweep removes nothing behind a link** (`a_sweep_does_not_follow_a_link_to_a_directory`, `a_sweep_removes_nothing_behind_a_link_that_replaces_a_directory` and `a_sweep_keeps_a_directory_whose_artifact_is_not_a_directory` in `engine/crates/fetch/src/lib.rs`). With no `.lock`, only an `artifact` that is a directory and not a link marks a directory of a fetch.
- **The credential goes to the bound origin on the first request, and no output holds it** (four more cases of the first of those two files, the other four cases of the second, the seven unit cases of `engine/crates/fetch/src/credential.rs`, and `a_private_location_installs_with_one_command` of `engine/crates/cli/tests/publish.rs`). A server records the bytes of each request, so a case reads what was sent. A location that a pull request edits to another origin receives no credential.
- **`vendor` refuses an argument with a scheme other than `https` or `http`, and the refusal prints the scheme alone** (the last four cases of `engine/crates/cli/tests/vendor_fetch.rs`, three of the nineteen unit cases of `engine/crates/cli/src/vendor_argument.rs`, and two cases of `engine/crates/cli/tests/no_fetch.rs`). A case reads both streams for each part of the argument. One case puts a directory at the path that the argument spells, and the run does not open it.
- **`vendor`, `diff`, `migrate` and `releases --index` print no part of an argument that can be a signed address and that nothing opens at** (the first four of the fourteen cases of `engine/crates/cli/tests/argument_not_shown.rs`, four more of those nineteen unit cases, and one more case of `engine/crates/cli/tests/no_fetch.rs`). The last of the four cases reads the opposite direction: a real path, and an absent path that opens with `./`, are named in full.
- **`publish`, the parser, an unknown word, `--root` and the names that `releases` takes print no part of such an argument** (the next three of those fourteen cases, the eighth to the tenth of those nineteen unit cases, and `a_recipe_name_of_the_shape_of_an_address_publishes_and_an_absent_one_is_not_printed` of `engine/crates/cli/tests/publish.rs`). The first of the three cases runs each command line with each form of an address. The second reads the opposite direction. The third holds that a verb that reads no root, such as `hook`, does not refuse one.
- **No verb prints such an argument on standard error** (the last seven of those fourteen cases, and the last nine of those nineteen unit cases). The first of the seven cases takes each verb, operand and option from the parser, so it runs a new verb with no edit. Another one holds the slug of a signed `--title`, and another one holds that an ordinary title hides no name. The last one reads the source of the crate, and it fails on a writer of standard error that does not apply the rule.
- **A dimension with no break is preserved, and a run that did not measure decides nothing about the version** (the sixteen unit cases of `engine/crates/compat/src/lib.rs`). No caveat line reads as a dimension line.
- **A version transition goes forward only, in numeric order** (the five unit cases of `engine/crates/compat/src/migrate.rs`). The two unit cases of `engine/crates/compat/src/payload.rs` hold only its color. The end-to-end cases of `engine/crates/cli/tests/diff.rs` and `engine/crates/cli/tests/migration.rs` hold the verbs over a published artifact. `the_ordinary_upgrade_is_not_refused` fails if `transition` becomes a currency check.
- **The fixture tree gives the recorded audit** (`the_fixture_tree_produces_the_recorded_audit` in `engine/crates/audit/tests/readings.rs`, against `engine/crates/audit/fixtures/audit.report`). The recorded report holds the adoption section in its empty shape only, and [HW-OBL-0154](../obligations/0154-the-adoption-decay-section-is-fixture-recorded-only-in-its-empty-shape.md) holds the rest.
- **Two audits of one corpus at one date are byte-identical** (`two_audits_of_one_corpus_at_one_date_are_byte_identical`), and **the creator reading accounts forevery half of this corpus** (`the_creator_reading_accounts_for_every_half_of_this_corpus`). These two run over this repository, so they assert a property and not a recorded report.
- **A finding comes from a declared input** (`a_finding_arrives_from_the_declared_window_and_leaves_when_the_date_moves` and `a_scope_pattern_with_an_ungoverned_entry_is_one_finding_that_lists_it`).
- **A wait ends when the corpus supplies what it waits on** (`a_wait_ends_when_the_corpus_supplies_what_it_waits_on`, `a_reading_that_still_waits_says_where_the_absence_lives`).
- **The store refuses a second reading at one lock and one date** (`a_reading_the_store_already_holds_is_not_appended_twice`, among the twelve unit cases of `engine/crates/audit/src/reading.rs`).
- **The colored audit strips to the plain audit** (`the_colored_audit_strips_to_the_plain_audit`), and **a painted name stays whole in the folded prose** (`the_layout_name_is_painted_inside_the_folded_prose`).

Record the audit report again with `HEADWATER_BLESS=1 cargo test -p headwater-audit --test readings`, and read the diff. A blessed fixture is the change.
