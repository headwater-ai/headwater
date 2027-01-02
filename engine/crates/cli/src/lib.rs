// SPDX-License-Identifier: Apache-2.0
//! The command line of `headwater`, declared once and derived.
//!
//! # What this replaced, and the contract that went with it
//!
//! Until [HW-DR-0033](../../../../docs/decisions/0033-q33-whether-the-command-line-is-derived-and-who-a-flag-belongs-to.md)
//! the parse was a loop over `std::env::args()` in `main`, with thirty-three
//! arms that read a flag and twenty that read a verb. Every flag of the binary
//! was admitted before the verb was decided, so a flag belonging to another
//! verb was accepted and did nothing: `headwater check --level L0` exited 0 and
//! wrote the report that `headwater check` writes. Two interface contracts and
//! [the check layer](../../../../docs/spec/check-layer.md) stated that as a promise.
//! The decision record withdraws it. A flag belongs to the verb that reads it,
//! and a verb refuses a flag it does not.
//!
//! # Why the types are a library and not a module of the binary
//!
//! An integration test cannot reach an item of a `[[bin]]` target, which is why
//! `tests/verbs.rs` used to read `main.rs` as **source text** and scrape the
//! `["word", …]` patterns out of it. A scrape is a parser of Rust that nothing
//! holds, and it would go blind the moment the arms stopped being written by
//! hand. With the surface here, that test holds [`command`] against
//! [`headwater_verbs::VERBS`] in both directions, over the tree `clap` itself
//! builds.
//!
//! # Where the words come from, and what is deliberately absent
//!
//! No `about` on a verb and no summary is written in this file. [`command`]
//! reads both off [`headwater_verbs::VERBS`] and puts them on the tree, because
//! a summary written here would be the fifth hand-kept copy of the verb list
//! that [#257](https://github.com/headwater-ai/headwater/issues/257) was filed
//! about. The correspondence is by command line rather than by a name repeated
//! at each variant: [`command`] walks the table and calls `mut_subcommand`, so
//! a verb renamed in one place and not the other is a verb the walk in
//! `tests/verbs.rs` reports.
//!
//! **A flag is the other way round, and for the reason `HW-DR-0033` gives.** A
//! flag belongs to the verb that reads it, so its description is written at the
//! declaration of that flag, here. `engine/crates/cli/tests/help.rs` holds every
//! argument of every command in the tree to carrying one, which is what stops
//! the next flag arriving undescribed the way `--facet`, `--tier`, `--arm`,
//! `--category` and `--seed` did.
//!
//! **A global flag is described once and printed twice.** [`GLOBALS`] carries a
//! one-line summary beside each description, and [`first_screen`] prints the
//! summaries rather than letting `clap` print the descriptions. The description
//! is the one `clap` propagates onto every verb page, so the long form is
//! reachable everywhere it was, and the screen a reader meets first is a list
//! rather than five paragraphs.
//! [HW-DR-0042](../../../../docs/decisions/0042-q42-what-one-screen-means-for-the-first-help-screen.md)
//! rules that, and it rules out `Arg::long_help` as the way to do it: `clap`
//! renders `long_help` for `--help` and `help` for `-h`, so the two spellings
//! would stop printing the same text.
//!
//! **A `///` comment on a derived item becomes help text.** The commentary on
//! the types below is `//` for that reason, and the module documentation you
//! are reading is `//!`, which `clap` does not read either. A house-style doc
//! comment on a variant or a field would be printed to a caller.
//!
//! Color is declared off. Nothing here emits an escape sequence, which is the
//! state the binary was already in and the state its recorded fixtures read.
//! `--no-color` is declared anyway, and it is declared as what it is: a caller
//! who writes it out of habit is answered rather than refused, and its help
//! says outright that this binary has no color to turn off. That is the
//! opposite of a flag whose name implies an effect it does not have.
//!
//! **The width is decided in [`paint`] and never by the terminal.** Every string
//! below is folded before `clap` sees it, because `clap` cannot fold at all in
//! this workspace and the feature that would let it reads the terminal. So the
//! strings here are written as one long line each and reach a caller folded.

pub mod adoption;
pub mod attributes;
pub mod corpus_root;
pub mod engine_line;
pub mod export;
pub mod harness;
pub mod harness_engines;
pub mod harness_plugin;
pub mod harness_retired;
pub mod harness_selection;
pub mod headers;
pub mod hook;
pub mod ignore_file;
pub mod json_words;
pub mod moving;
pub mod paint;
pub mod propose;
pub mod published;
pub mod refusals;
pub mod releases;
pub mod route;
pub mod scaffolding;
pub mod schemeless;
pub mod setup;
pub mod split;
pub mod strict_json;
pub mod survey;
pub mod taxonomy_graph;
pub mod vendor_argument;

/// What every output-target help says about a run that refuses.
///
/// One sentence with six readers — the two `--json` descriptions below and the
/// four `--format` ones — for the reason [`JSON_BESIDE_FORMAT`] gives: six
/// literals agree until somebody edits one of them.
/// [HW-DR-0043](../../../../docs/decisions/0043-q43-whether-a-refusal-under-json-is-a-json-document.md) rules
/// that `--json` names the shape of an artifact and moves neither the stream a
/// refusal is written on nor the grammar it is written in. So a consumer reads
/// nothing on standard output when a run refuses, and reads the account on the
/// other stream.
///
/// **It says "refuses" and not "exits non-zero", because those are different
/// sets.** Six of the thirteen reasons `check` exits 1 are decided after the
/// report is already on standard output, which
/// `docs/interfaces/headwater-check.md` states under *Exit status*. A refusal
/// is decided before anything is written.
///
/// A macro and not a `const`, because the six readers reach it through
/// [`concat!`], which takes a literal and never a name.
macro_rules! a_refusal_is_not_an_artifact {
    () => {
        "A run that refuses writes nothing here: the account is one English sentence on standard \
         error and the status is 1"
    };
}

/// What `--json` says on a verb that also declares `--format`.
///
/// One constant with four readers rather than four literals that agree until
/// somebody edits one of them. It is not the copy of the verb list that
/// [#257](https://github.com/headwater-ai/headwater/issues/257) rules against:
/// it is one sentence about one flag, and the flag means the same thing at
/// every declaration of it because [`Verb`]'s dispatch maps all four onto the
/// one value `--format json` already named.
///
/// **Stating both is refused and never resolved.** `conflicts_with` is what
/// refuses it, so the refusal is `clap`'s message under this binary's exit 1.
/// The alternative was a precedence rule, and a precedence rule is how a caller
/// states a value and the engine substitutes its own — which is the defect
/// [#337](https://github.com/headwater-ai/headwater/issues/337) and
/// [#338](https://github.com/headwater-ai/headwater/issues/338) are open about.
const JSON_BESIDE_FORMAT: &str = concat!(
    "write this run as one JSON document on standard output. It is the artifact `--format json` \
     writes, byte for byte. A run that states both is refused rather than resolved, because two \
     names for one target is a question answered twice. ",
    a_refusal_is_not_an_artifact!()
);

/// What `--json` says on a verb that declares no `--format`.
///
/// These four have two renderings and not four, so the flag is a boolean rather
/// than a second `--format` whose closed set would hold two values. `--format`
/// stays where it is on the four verbs that have it, because #321 asks that
/// `--json` be accepted where `--format json` already is and never that it
/// replace anything.
const JSON_ALONE: &str = concat!(
    "write this run as one JSON document on standard output, instead of the report a person \
     reads. The document names its own shape in a `version` member, so a consumer pins that \
     rather than the version of this engine. It moves no exit status. ",
    a_refusal_is_not_an_artifact!()
);

/// What `--root` says, on the first screen and on every verb page.
///
/// One sentence, so the summary and the description are the same string. The
/// four flags below it are the ones whose description is a paragraph.
const ROOT_TEXT: &str = "the repository to read. Defaults to the working directory";

/// What `-V, --version` says on a verb page.
const VERSION_TEXT: &str = "the version of this engine. It is the number a package's \
    `requires_engine` range is read against, and it is the number to quote in a bug report. One \
    line on standard output, and no repository is needed to ask";

/// What `--build-label` says on a verb page.
const BUILD_LABEL_TEXT: &str = "the label that the person who built this engine gave the build, \
    on one line of standard output. An engine built with no label writes nothing there, and one \
    sentence on standard error. The status is 0 in both cases, and no repository is needed to \
    ask. A builder sets the label with the variable `HEADWATER_BUILD_LABEL` of the build, and a \
    repository asks for one with the `engine_label` line of `.headwater/taxonomy.yml`. A label \
    is a name that a builder chose, and it proves nothing about the bytes of the executable";

/// What `--wide` says on a verb page.
const WIDE_TEXT: &str = "lay the help, and the report of `headwater check`, out at the width \
    `COLUMNS` states, held to the range 80 to 120. A reading that is absent or is not a number \
    gives 80, which is what a run with no flag gives. Without it nothing reads `COLUMNS`, so a run \
    piped into a file and a run under a terminal write the same bytes. A shell keeps `COLUMNS` to \
    itself, so the form that carries it is `COLUMNS=100 headwater --wide --help`. A run that lays \
    nothing out, a machine format included, refuses it rather than accepting a flag that does \
    nothing";

/// What `--no-color` says on a verb page.
///
/// [HW-DR-0045](../../../../docs/decisions/0045-coloring-the-cli-and-where-the-banner-goes.md)
/// rewrites this rather than patches it: the sentence it stated before this
/// ruling is the opposite of the behavior below.
const NO_COLOR_TEXT: &str = "force plain text on both streams: bold and dim weight and glyphs, no \
    escape sequence. Without it, this binary senses whether each stream is a terminal and renders \
    color there, plain text otherwise. `NO_COLOR`, set to any value, has the same effect. It is \
    declared so that a caller who writes it out of habit is answered rather than refused";

/// What `--no-banner` says on a verb page.
///
/// [HW-DR-0045](../../../../docs/decisions/0045-coloring-the-cli-and-where-the-banner-goes.md)
/// scopes the masthead to the root screen alone, so this flag is accepted and
/// honestly described as inert everywhere else, the posture `--no-color`
/// already set for a flag that changes nothing on the verb page carrying it.
const NO_BANNER_TEXT: &str = "suppress the masthead: the line naming this binary and its version, \
    and the rule beneath it, that the root help screen alone prints above `Usage:`. \
    `HEADWATER_NO_BANNER`, set to any value, has the same effect. It is accepted, and inert, on \
    every verb's own page, the same posture `--no-color` already takes for a flag that changes \
    nothing there";

/// The form of a suppression directive, printed below the flags of `headwater
/// help check`.
///
/// The `suppressions` block of the report names this page when no directive
/// applied, because an adopter has no other place in the engine to read the
/// form (#1984). It is laid out by hand, inside 80 columns, because
/// [`paint::painted`] folds an `about` and a `help` and never an `after_help`,
/// and a fold would break the example across lines. The fields are the ones
/// `headwater_check::suppression` reads, and the assurance model states why
/// `until` and `reason` are required.
const CHECK_AFTER_HELP: &str = "\
Directives:
  An author marks a deliberate exception with a directive: an HTML comment
  in the document that holds the finding.

    <!-- headwater allow=RULE scope=block until=DATE reason=REASON note=WHY -->

  RULE is the rule the finding names. scope=block covers the block the
  comment is in, or the block after it when the comment stands alone.
  scope=sentence covers the sentence just before the comment in its block,
  so write it after that sentence. scope=file covers the whole document.
  until is a date, YYYY-MM-DD, and it is required: once it passes, the
  directive hides nothing and the finding is reported again. REASON is
  false_positive where the rule is wrong, or accepted_deviation where the
  rule is right and the text stands anyway. note is optional prose for the
  next reader. The suppressions block of the report counts the findings
  each directive hides.";

/// One global flag, as the first screen prints it and as a verb page prints it.
///
/// The summary and the description are declared together, at the flag, which is
/// what #321 clause 5 asks of a short form: a summary written a second time
/// somewhere else is the second copy of a description that
/// [#257](https://github.com/headwater-ai/headwater/issues/257) was filed
/// about. The table is here rather than in `headwater-verbs`, where
/// [`headwater_verbs::Verb`] declares the same pair for a verb, because
/// `HW-DR-0033` rules that a flag belongs to the verb that reads it and that its
/// description is written at the declaration of that flag. A global flag is
/// declared in this file, so its summary is too.
///
/// [HW-DR-0042](../../../../docs/decisions/0042-q42-what-one-screen-means-for-the-first-help-screen.md)
/// holds `summary` to one line of the first screen, and
/// `engine/crates/cli/tests/help.rs` is what holds it.
#[derive(Debug)]
pub struct Global {
    /// The identifier `clap` knows the argument by.
    ///
    /// The entry is bound to the flag by this rather than by a name that
    /// resembles it, so a flag that arrives with no entry is reported against
    /// the identifier a reader of the parser will recognize.
    pub id: &'static str,
    /// The flag as the first screen names it: every spelling, and any value.
    pub name: &'static str,
    /// One line of the first screen, for a reader who is choosing a verb.
    pub summary: &'static str,
    /// The whole of it, which is what `clap` carries onto every verb page.
    pub description: &'static str,
}

impl Global {
    /// Whether this entry is the entry of the argument `clap` calls `id`.
    #[must_use]
    pub fn covers(&self, id: &str) -> bool {
        self.id == id
    }
}

const ROOT: Global = Global {
    id: "root",
    name: "--root <path>",
    summary: ROOT_TEXT,
    description: ROOT_TEXT,
};

const VERSION: Global = Global {
    id: "version",
    name: "-V, --version",
    summary: "the version of this engine, on one line, from anywhere",
    description: VERSION_TEXT,
};

const BUILD_LABEL: Global = Global {
    id: "build_label",
    name: "--build-label",
    summary: "the label this engine was built with, on one line",
    description: BUILD_LABEL_TEXT,
};

const WIDE: Global = Global {
    id: "wide",
    name: "--wide",
    summary: "lay the help and the check report out at `COLUMNS`, 80 to 120",
    description: WIDE_TEXT,
};

const NO_COLOR: Global = Global {
    // `clap`'s derive takes the identifier from the field and not from the
    // spelling, so this is `no_color` where the flag is `--no-color`.
    id: "no_color",
    name: "--no-color",
    summary: "force plain text, no matter what either stream senses",
    description: NO_COLOR_TEXT,
};

const NO_BANNER: Global = Global {
    id: "no_banner",
    name: "--no-banner",
    summary: "suppress the masthead this binary prints on the root screen",
    description: NO_BANNER_TEXT,
};

/// `-h, --help` is `clap`'s own argument, so this entry supplies the first
/// screen's line for it and states what `clap` puts on a verb page.
///
/// The description is the only one of the five this repository did not write.
/// `Command::mut_arg` panics before the build adds the argument, and
/// `Command::mut_args` documents that it does not reach the built-in help
/// argument at all.
/// [HW-OBL-0158](../../../../docs/obligations/0158-clap-owns-the-help-flag-so-h-help-reads-print-help-on-all-32-verb-pages.md)
/// holds the gap and names the route that would close it.
const HELP: Global = Global {
    id: "help",
    name: "-h, --help",
    summary: "this screen, or the long form of one verb",
    description: "Print help",
};

/// The order the first screen prints the global flags in.
///
/// Named constants rather than positions, so that a reordering here cannot
/// silently give one flag another flag's summary.
pub const GLOBALS: &[&Global] = &[
    &ROOT,
    &VERSION,
    &BUILD_LABEL,
    &WIDE,
    &NO_COLOR,
    &NO_BANNER,
    &HELP,
];

use clap::{Command, CommandFactory, FromArgMatches, Parser, Subcommand};
use headwater_check::Date;
use std::path::PathBuf;

// Every command line this binary answers to.
//
// The subcommand is optional because `headwater` with no verb has a message of
// its own, and because `--version` answers from outside a corpus with no verb
// in front of it.
#[derive(Parser, Debug)]
#[command(
    name = headwater_verbs::BINARY,
    bin_name = headwater_verbs::BINARY,
    color = clap::ColorChoice::Never,
    disable_help_subcommand = true,
    disable_version_flag = true
)]
pub struct Cli {
    #[arg(
        long,
        global = true,
        value_name = "path",
        help = ROOT_TEXT
    )]
    pub root: Option<PathBuf>,

    // `-V` and `--version`, held here rather than by `clap`.
    //
    // `clap` prints `{name} {version}`, and this binary prints the version
    // alone: the value is `headwater_resolve::release::ENGINE`, which is what
    // a `requires_engine` range is read against, so a caller pastes one line
    // into a bug report and a reader compares it to a range.
    #[arg(
        short = 'V',
        long,
        global = true,
        help = VERSION_TEXT
    )]
    pub version: bool,

    // `--build-label`, the second fact about this binary, beside the version
    // and never joined to it. A command line that asks for both is refused,
    // because the two answers would then share one standard output.
    #[arg(
        long,
        global = true,
        conflicts_with = "version",
        help = BUILD_LABEL_TEXT
    )]
    pub build_label: bool,

    // `--wide`, which is the one reader of `COLUMNS` in this binary.
    //
    // It is declared here so that a caller meets it in the help and so that a
    // verb refuses it in the one place it means nothing. `paint::width` reads
    // the raw arguments for it rather than this field, because the answer is
    // needed to build the tree that produces this field.
    #[arg(
        long,
        global = true,
        help = WIDE_TEXT
    )]
    pub wide: bool,

    // `--no-color`, which is a flag this binary has nothing to turn off with.
    //
    // Declaring a flag that changes no byte is the defect
    // [#337](https://github.com/headwater-ai/headwater/issues/337) and
    // [#338](https://github.com/headwater-ai/headwater/issues/338) are filed
    // about, and this is the case those two are not: there the name implies a
    // narrowing the code does not perform and the caller is told nothing, and
    // here the help states the whole truth in its first sentence. What it buys
    // is that `headwater check --no-color` runs, where it exited 1 before, and
    // a caller who writes the near-universal spelling meets an answer rather
    // than a refusal about a flag every other tool carries.
    #[arg(
        long = "no-color",
        global = true,
        help = NO_COLOR_TEXT
    )]
    pub no_color: bool,

    // `--no-banner`, accepted (and inert) on every verb page, the same
    // posture `--no-color` above already takes for a flag that changes
    // nothing on the page carrying it. `paint::banner_suppressed` reads the
    // raw command line for it rather than this field, for the reason
    // `paint::width` reads the raw arguments for `--wide`: the answer is
    // needed to build the tree that produces this field.
    #[arg(
        long = "no-banner",
        global = true,
        help = NO_BANNER_TEXT
    )]
    pub no_banner: bool,

    #[command(subcommand)]
    pub verb: Option<Verb>,
}

// The first word.
//
// The order is [`headwater_verbs::VERBS`]' order, which is the order the first
// screen prints and the order the generated verb index carries.
#[derive(Subcommand, Debug)]
pub enum Verb {
    #[command(after_help = CHECK_AFTER_HELP)]
    Check {
        #[arg(
            long,
            help = "exit non-zero when a finding is an error, or when a control declared \
                    `posture: blocking` discharges a finding of any severity. Without it the run \
                    is advisory and always exits 0, which is the default the engine architecture fixes"
        )]
        strict: bool,
        #[arg(
            long,
            help = "write the patch that rides with a finding, in this working tree. A finding \
                    carries one only when the fix is mechanical and total, and a finding an author \
                    suppressed carries none. Every patch is held against the bytes it names and \
                    the result is read back before it lands, so a file whose shape this engine \
                    guessed wrong is refused with nothing written. The report that follows is the \
                    run after the write, and the account of what was written goes to standard \
                    error. It exits non-zero on a refusal"
        )]
        fix: bool,
        #[arg(
            long,
            help = "offer a baseline stamp on each `governs`-like edge that records no \
                    `verified_revision`: the digest the edge reaches now, with `verified_as: \
                    baseline` beside it, which says that nobody read the target against the \
                    document. It needs no `--change`. With `--fix` it writes each stamp, and \
                    without it each is reported at `info`. An edge the change states was re-read \
                    takes a reading stamp instead, with no marker"
        )]
        baseline: bool,
        #[arg(
            long = "no-cache",
            help = "read and write no cache, and evaluate every instance. This run and a cached \
                    one write the same bytes to standard output, and a difference between them is \
                    a defect in the cache rather than a result"
        )]
        no_cache: bool,
        #[arg(
            long,
            value_name = "date",
            value_parser = a_date,
            help = "the date to evaluate against, as `YYYY-MM-DD`. Defaults to today. The check layer \
                    makes the clock an injected value rather than a syscall inside a check, and \
                    this flag is where it is injected: same corpus, same lock, same date, same \
                    bytes"
        )]
        now: Option<Date>,
        #[arg(
            long,
            value_name = "manifest",
            help = "the manifest of a change, which the rules that read a transition use. It \
                    does not narrow the documents that the run checks. The first line is \
                    `headwater change 1`, and a file that opens with anything else is refused \
                    rather than read. Each line after it names one document \
                    the change carries, as `added<tab><path>` or `prior<tab><path><tab><file>`, \
                    and the second form names a file holding the bytes that stood before the \
                    change. A document the manifest does not name did not change. It is what a \
                    rule that reads a transition needs, and without it every instance of such a \
                    rule is reported as skipped rather than passed. This engine walks no history: \
                    the caller anchors the prior version to the state on the branch where the \
                    change lands, which the check layer fixes as the merge base of a proposed change and \
                    the committed `HEAD` of a working-tree hook. Every path is held against the \
                    corpus this run walks, and one that reaches no row of it is counted and named \
                    in the report rather than absorbed. Each path is written from the git top \
                    level, as `headwater change` writes it, and the run strips the root's own \
                    prefix below that top level. A path outside the root reaches no rule and is \
                    named in the report. No other path is normalized, so `./docs/a.md` reaches \
                    no row. What this engine cannot check is whether the manifest tells \
                    the truth: a line that says `added` for a document that already stood, and a \
                    document the change carried and the manifest omits, are both invisible without \
                    the history that the check layer rules out as an input"
        )]
        change: Option<PathBuf>,
        #[arg(
            long = "read-set",
            value_name = "path",
            help = "write the read set of this run to a file. The report carries it too, under \
                    `--verbose`. The artifact is what decides whether a verdict survives a merge without running \
                    the checks again, and `headwater gate` is what reads it"
        )]
        read_set: Option<PathBuf>,
        #[arg(
            long,
            value_name = "path",
            help = "write the register of this run to a file as well as to the report. The assurance model \
                    makes it a projection of the `obligations` and `controls` declarations, \
                    generated and never authored: every obligation with its disposition, every \
                    control with its health, and what escaped under each"
        )]
        register: Option<PathBuf>,
        #[arg(
            long,
            value_name = "text|json|sarif|markdown",
            help = concat!(
                "which vocabulary to write the run in. `text` is the report a person reads and \
                 the default. `sarif` is what a forge ingests as a check run, `markdown` is a \
                 job summary or a review comment, and `json` is the finding shape the assurance model \
                 declares, for an adapter nobody here wrote. `sarif` writes its own loss set \
                 into the artifact. `markdown` declares one in the source and not in the \
                 artifact, because nothing it writes is machine-readable. `text` declares two \
                 drops there too, the routing of each skip and, without `--verbose`, the scope \
                 of each rule and the read set, and carries the census and the graph that no \
                 other format holds. `json` declares one there as well, the \
                 per-document account of coverage, and writes no loss set of its own. ",
                a_refusal_is_not_an_artifact!()
            )
        )]
        format: Option<String>,
        #[arg(long, conflicts_with = "format", help = JSON_BESIDE_FORMAT)]
        json: bool,
        #[arg(
            long,
            help = "add the scope of each rule, the read set with a digest for each input, the \
                    census row of each excluded file and of each file that is not a document, and \
                    the record of each finding the adoption block holds, to the report. Without it \
                    the report is the census, the counts and the findings, the census counts the \
                    files of each of those two classes, and the checks block gives the size of the \
                    read set alone. The flag changes the \
                    text report and nothing else, so it is refused beside `--format json`, \
                    `--format sarif`, `--format markdown` and `--json`, where it would do \
                    nothing"
        )]
        verbose: bool,
        #[arg(
            long = "path",
            value_name = "pattern",
            help = "report only the findings on a path this pattern matches, repeatable. Write \
                    the pattern relative to the corpus root, as a finding path is written. \
                    Every document is still evaluated: the filter narrows the printed findings, \
                    the --strict exit and what --fix writes, and the report says how many \
                    findings it held back. A pattern that matches no file and no finding is \
                    named, and it fails a --strict run"
        )]
        path: Vec<String>,
    },
    Survey(survey::SurveyArgs),
    Change {
        // Optional here and required by the verb, on the terms `gate` already
        // states for `--read-set`: the refusal names what a base revision is
        // and points at the two anchors the check layer (docs/spec/check-layer.md) fixes, which a
        // missing-argument message from the parser cannot.
        #[arg(
            value_name = "base-rev",
            help = "the revision to compare the working tree against. The check layer fixes two: the \
                    committed `HEAD` for a working-tree hook, and the merge base of a proposed \
                    change for a CI job. It must be an ancestor of `HEAD`: this verb refuses \
                    any other revision, and names the merge base to pass, except in a \
                    shallow clone or where there is none"
        )]
        base: Option<String>,
        #[arg(
            value_name = "out-dir",
            help = "the directory to write the manifest and the prior versions into. The caller \
                    owns this directory and removes it; this verb only ever creates inside it. \
                    The manifest's own path, `<out-dir>/manifest`, is printed on standard output, \
                    which is the file `headwater check --change` takes"
        )]
        out: Option<PathBuf>,
        #[arg(
            long = "verified",
            value_name = "path",
            help = "state that you re-read the document at <path> in this change, repeatable. \
                    Each one is a `verified` line in the manifest. It is the route for a second \
                    change on the day the document's `last_verified` already reads. `headwater \
                    check --fix --change` then records `verified_revision` on a suspect entry \
                    that document declares only where the change also carries what the entry \
                    reaches; name any other entry with --verified-edge. The path is relative \
                    to the repository root and need not be in the diff"
        )]
        verified: Vec<String>,
        #[arg(
            long = "verified-edge",
            num_args = 2,
            value_names = ["path", "target"],
            help = "state that you re-read the one entry of the document at <path> whose \
                    target is <target>, repeatable. Each one is a `verified\\t<path>\\t<target>` \
                    line in the manifest, and `headwater check --fix --change` then records \
                    `verified_revision` on that entry if it is suspect. Each entry carries its \
                    own `verified_revision`, so this is how you stamp an entry whose target \
                    this change does not carry. <target> is the target as the entry writes it, \
                    or a path its pattern matches. Neither path need be in the diff. \
                    `headwater check --change` lists each pair that names no entry, because it \
                    stamps nothing"
        )]
        verified_edge: Vec<String>,
        #[arg(
            long = "tracked-only",
            help = "leave out every file the working tree holds and the index does not. A \
                    commit gate passes this, because the commit does not carry an untracked \
                    file, and a rule that reads what a change adds must not refuse the commit \
                    for one. A staged new file is in the index, so it is still named"
        )]
        tracked_only: bool,
    },
    Observe {
        #[arg(
            value_name = "verification",
            help = "the identifier of a verification that passed, repeatable. Each one is a \
                    `kind: verification` entry of `.headwater/observations.yml`, written or \
                    replaced"
        )]
        verifications: Vec<String>,
        // Optional here and required by the verb, on the terms `change` states
        // for its base revision: the refusal names what a commit is for.
        #[arg(
            long,
            value_name = "sha",
            help = "the commit the verifications passed at, 4 to 40 hexadecimal digits, such as \
                    `$GITHUB_SHA` in a CI job. It is recorded as provenance and never compared \
                    with the history of this clone"
        )]
        commit: Option<String>,
    },
    Gate {
        // Optional here and required by the verb, so that the refusal a caller
        // reads is the one the verb wrote: it names what a read set is and how
        // to produce one, which a missing-argument message cannot.
        #[arg(
            long = "read-set",
            value_name = "path",
            help = "the read set to hold against this tree, and it is required here. \
                    `headwater check --read-set <path>` is what writes one. The artifact is what \
                    decides whether a verdict survives a merge without running the checks again"
        )]
        read_set: Option<PathBuf>,
        #[arg(
            long,
            value_name = "date",
            value_parser = a_date,
            help = "the day the question is asked about, as `YYYY-MM-DD`. Defaults to today. A run \
                    that read the clock is void on any other day"
        )]
        now: Option<Date>,
        #[arg(long, help = JSON_ALONE)]
        json: bool,
    },
    Conformance {
        #[arg(
            long,
            value_name = "name",
            help = "the rung to ask about, by the name the package declares. It exits non-zero on \
                    a gap under that rung that no live waiver covers. It never moves the level the \
                    report states, which is computed from met rules alone"
        )]
        level: Option<String>,
        #[arg(
            long,
            value_name = "date",
            value_parser = a_date,
            help = "the date to evaluate against, as `YYYY-MM-DD`. Defaults to today"
        )]
        now: Option<Date>,
        #[arg(long, help = JSON_ALONE)]
        json: bool,
    },
    // No flag at all. The verb computes one answer about the tree in front of
    // it, and every input it has is the tree.
    Derived {},
    // One operand, the directory a site generator wrote. An `Option`, so that
    // a missing one reaches the verb's own sentence rather than `clap`'s.
    Site {
        #[arg(
            value_name = "site-dir",
            help = "the directory a site generator wrote, such as MkDocs' `site/`"
        )]
        dir: Option<PathBuf>,
    },
    // The four operands git hands a merge driver, in git's order. Each is an
    // `Option` so that a missing one reaches the verb's own sentence rather
    // than `clap`'s, which is the posture every positional of this parse takes.
    MergeDriver {
        #[arg(
            value_name = "ancestor",
            help = "the file git wrote the common ancestor's version into, `%O`. Not read"
        )]
        ancestor: Option<String>,
        #[arg(
            value_name = "current",
            help = "the file holding the current side's version, `%A`. Left byte for byte, because git reads the merge result from it"
        )]
        current: Option<String>,
        #[arg(
            value_name = "other",
            help = "the file holding the other side's version, `%B`. Not read"
        )]
        other: Option<String>,
        #[arg(
            value_name = "path",
            help = "the path of the artifact in the tree, `%P`. It decides which producer the message names"
        )]
        path: Option<String>,
    },
    Route {
        #[arg(
            value_name = "task description",
            help = "what you are about to do, in your own words. Every word after the verb that is \
                    no option is one description, so it needs no quoting to hold together"
        )]
        task: Vec<String>,
        #[arg(
            long = "path",
            value_name = "path",
            help = "one path, read whole: never split at a space, and with no white space and no \
                    punctuation taken off its ends. Give it once for each path. A caller that holds a path and no prose, \
                    such as a hook, asks with this and needs no task description"
        )]
        paths: Vec<String>,
        #[arg(
            long,
            value_name = "n",
            value_parser = a_budget,
            help = "how many ranked pointers it may offer. It never removes a document that \
                    governs a path the task named, and it says how many it withheld. Five by \
                    default"
        )]
        budget: Option<usize>,
        #[arg(long, help = JSON_ALONE)]
        json: bool,
    },
    Neighbors {
        #[arg(
            value_name = "task description",
            help = "what you are about to do, in your own words. Every word after the verb is one \
                    description, so it needs no quoting to hold together"
        )]
        task: Vec<String>,
        #[arg(
            long,
            value_name = "dir",
            help = "the directory holding the fetched model files the pin in \
                    `.headwater/embedding.yml` names. `.headwater/models` by default"
        )]
        model: Option<PathBuf>,
        #[arg(
            long,
            value_name = "n",
            value_parser = a_budget,
            default_value_t = 10,
            help = "how many documents it prints, nearest first"
        )]
        top: usize,
        #[arg(long, help = JSON_ALONE)]
        json: bool,
    },
    Explain {
        #[arg(
            value_name = "path|identifier",
            help = "the document to explain, as a path under the corpus root or as the identifier \
                    it declares"
        )]
        target: Option<String>,
        #[arg(long, help = JSON_ALONE)]
        json: bool,
        #[arg(
            long,
            value_name = "n",
            value_parser = a_budget,
            requires = "json",
            help = "write at most the first n entries of each `paths` list under `--json`. \
                    `matched`, `total` and `governed_entries` still count every entry"
        )]
        paths_at_most: Option<usize>,
    },
    Show {
        #[arg(
            value_name = "path|identifier",
            help = "the document to print, as a path under the corpus root or as the identifier \
                    it declares"
        )]
        target: Option<String>,
    },
    Query {
        #[arg(
            value_name = "expression",
            help = "the expression to run, and no document of this repository states what one is"
        )]
        expression: Vec<String>,
    },
    Capture {
        #[arg(
            long,
            value_name = "text|json",
            help = concat!(
                "`text` is the report a person reads and the default, and `json` is the same \
                 numbers for a program. Neither carries a reading the store does not hold. ",
                a_refusal_is_not_an_artifact!()
            )
        )]
        format: Option<String>,
        #[arg(long, conflicts_with = "format", help = JSON_BESIDE_FORMAT)]
        json: bool,
    },
    Mcp {
        #[arg(
            long,
            value_name = "date",
            value_parser = a_date,
            help = "the date to evaluate against, as `YYYY-MM-DD`. Defaults to today. It is read \
                    once and fixed for the life of the server, and every result states it"
        )]
        now: Option<Date>,
        #[arg(
            long,
            help = "register the working-tree write class, which is `new` and `fix`. AI integration keeps \
                    it off by default, because a client may connect to a checkout that the user \
                    did not intend to change, so the consent is a word somebody typed rather than \
                    a setting a tree carries. A tool that lands a change is registered by no \
                    switch. The first call that moves a byte ends the server: it walked the corpus \
                    once, so every later answer would be about a tree that is gone"
        )]
        write: bool,
    },
    New {
        #[arg(
            value_name = "kind",
            help = "the kind of document to scaffold, by the name the resolved taxonomy declares \
                    for it"
        )]
        kind: Option<String>,
        #[arg(
            long,
            value_name = "text",
            help = "what the document is called. Required, because the facet in the `name` role \
                    comes from it, and so does the file name unless the shelf's layout or \
                    `--file-name` names the file"
        )]
        title: Option<String>,
        #[arg(
            long,
            value_name = "text",
            help = "the one sentence a reader meets where a list of documents is rendered. \
                    Fills the facet in the `scent` role directly, exactly as `--title` fills the \
                    one in the `name` role. Without it the field carries a prompt, and a person \
                    edits the front matter by hand before the document is current"
        )]
        summary: Option<String>,
        #[arg(
            long,
            value_name = "relation=identifier",
            value_parser = a_pair,
            help = "an edge to propose, as a relation and the identifier of the document at the \
                    other end. Repeatable. It is refused unless the taxonomy declares \
                    `created_by: scaffold` on the relation, unless both ends are kinds the \
                    relation permits, and unless the target resolves. Where reciprocity is \
                    required and the new document opens at an initial state, the far half is \
                    owed until the document leaves that state, and `headwater check --fix` \
                    writes it then. In every other case the far half is written into the \
                    target document at once"
        )]
        relates: Vec<(String, String)>,
        #[arg(
            long,
            value_name = "facet=value",
            value_parser = a_pair,
            help = "a value for a facet this kind requires, or for a facet the shelf path binds \
                    to a folder, as `<facet>=<value>`. Give it once for each facet: a \
                    facet given twice is refused. A bound facet's value names the folder and is \
                    not written into the document, and where `--title` fills that facet the two \
                    must name one title. Any other facet is refused, \
                    and so is a value outside a closed set, with the set printed. A facet that a \
                    declaration decides is refused too: an engine role decides its facet's \
                    value, and the kind decides the discriminator of a heterogeneous shelf"
        )]
        facet: Vec<(String, String)>,
        #[command(flatten)]
        placing: scaffolding::Placing,
        #[arg(
            long,
            value_name = "who",
            help = "who drafted the document, written as `drafted_by` under `provenance`. \
                    Defaults to `git config user.name` when the root is inside a git work tree, \
                    and to nothing outside one. An agent passes its own identifier, because the \
                    default names the person whose checkout it runs in. An empty value or one \
                    with a control character is refused"
        )]
        drafted_by: Option<String>,
        #[arg(
            long,
            value_name = "date",
            value_parser = a_date,
            help = "the date the document is stamped with, as `YYYY-MM-DD`. Defaults to today's date in UTC, \
                    which can be one day off your local date"
        )]
        now: Option<Date>,
    },
    Infer {
        #[arg(
            long,
            value_name = "name",
            help = "who owns the debt it proposes. Required with `--write`, because an owner is \
                    the field that ranks declared debt above a suppression and this engine will \
                    not invent one"
        )]
        owner: Option<String>,
        #[arg(
            long,
            value_name = "date",
            value_parser = a_date,
            help = "the last day the tasks it proposes hold, as `YYYY-MM-DD`. Ninety days out by \
                    default"
        )]
        until: Option<Date>,
        #[arg(
            long,
            help = "put the payload in the lock, which is committed and reviewed. Without it \
                    nothing is written. The payload holds only the pairs whose findings would \
                    fail `check --strict`: errors, and any finding a blocking control \
                    discharges. Advisory findings stay live in the report"
        )]
        write: bool,
        #[arg(
            long = "move",
            num_args = 2,
            value_names = ["from", "to"],
            conflicts_with_all = ["write", "owner", "until"],
            help = "after a document or a directory moved, carry every pair of debt that names \
                    `<from>` to `<to>`, in the task that holds it. It runs no check and changes \
                    nothing else in the lock"
        )]
        moved: Option<Vec<String>>,
        #[arg(
            long,
            value_name = "folder",
            conflicts_with_all = ["owner", "until", "moved", "now"],
            help = "propose the front matter of each page under `<folder>` that has none, from \
                    what the page already shows, and mark every value as proposed. It prints the \
                    headers, and `--write` puts them in the files. It proposes no debt"
        )]
        headers: Option<String>,
        #[arg(
            long,
            value_name = "date",
            value_parser = a_date,
            help = "the date to evaluate against, as `YYYY-MM-DD`. Defaults to today"
        )]
        now: Option<Date>,
    },
    Generate {
        #[arg(
            long,
            help = "write nothing and exit non-zero when what is committed is not what a run \
                    produces. It reads the corpus through the lock, so it answers whether a \
                    derived artifact is current"
        )]
        check: bool,
    },
    Import {
        #[arg(
            value_name = "name",
            help = "which declared import to read, by the name its block carries in \
                    `.headwater/taxonomy.yml`. One declared import needs no name and two do, \
                    because choosing for the caller would import whichever the file listed first"
        )]
        name: Option<String>,
        #[arg(
            long,
            value_name = "digest",
            help = "the digest to check the snapshot against. It defaults to the `digest` of the \
                    import block in `.headwater/taxonomy.yml`, and the verb refuses when neither \
                    is there rather than reading an unpinned directory"
        )]
        expect: Option<String>,
        #[arg(
            long,
            help = "write the edge halves into the documents at their near ends. Without it the \
                    edges are reported and nothing is touched"
        )]
        write: bool,
    },
    Split(split::SplitArgs),
    Export {
        #[arg(
            long,
            value_name = "name",
            help = "which declared export profile to emit. Every declared profile by default, so \
                    a filtered audience is never omitted by accident"
        )]
        profile: Option<String>,
        #[arg(
            long,
            value_name = "json|jsonschema",
            help = concat!(
                "the emitter target. `json` is the native property graph with no loss and \
                 `jsonschema` constrains front matter. The other five targets of the engine architecture parse \
                 and report the consumer each one waits on. With this flag the artifact goes to \
                 standard output and no declared output path is touched. ",
                a_refusal_is_not_an_artifact!()
            )
        )]
        format: Option<String>,
        #[arg(
            long,
            value_name = "date",
            value_parser = a_date_as_written,
            conflicts_with = "check",
            help = "the generation time the artifact states, as `YYYY-MM-DD`. Absent by default, \
                    because an artifact that `--check` compares by byte cannot carry a clock \
                    reading. Distribution and federation asks a filtered export that leaves the repository to state \
                    one, and this is where it is injected: into the output of `--format`, and \
                    into a declared export that states `committed: false`. A run that selects a \
                    committed export is refused"
        )]
        at: Option<String>,
        #[arg(
            long,
            help = "write nothing and exit non-zero when a declared output is not what a run \
                    produces. It holds every export the taxonomy names a path for to regeneration"
        )]
        check: bool,
        #[arg(
            long,
            value_name = "dir",
            conflicts_with_all = ["check", "format", "json"],
            help = "write every projection declared `committed: false` in full under this \
                    directory, at its declared path, and nothing in the tree. A shelf index \
                    declared so keeps a pointer page in the tree, and this is where its full list \
                    is built. The directory is made if it is not there"
        )]
        into: Option<std::path::PathBuf>,
        #[arg(long, conflicts_with = "format", help = JSON_BESIDE_FORMAT)]
        json: bool,
    },
    Sweep {
        #[command(subcommand)]
        word: Option<SweepWord>,
    },
    Probe {
        #[command(subcommand)]
        word: Option<ProbeWord>,
    },
    Init {
        #[arg(
            long,
            value_name = "dir",
            help = "the corpus root to declare. Proposed from the tree by default"
        )]
        corpus: Option<String>,
        #[arg(
            long,
            value_name = "name",
            help = "the package to take. `headwater/standard` by default"
        )]
        package: Option<String>,
        #[arg(
            long,
            help = "append a `-merge` line to `.gitattributes` for each fold \
                    `headwater taxonomy resolve` and `headwater generate` write in this tree and a \
                    `merge=union` line for each append-only store the engine writes and a \
                    `.headwater/** eol=lf` line where no line sets `eol` there, and \
                    print the two `git config` lines that name `headwater merge-driver` and the \
                    `info/attributes` lines that select it. A clone that already names the driver \
                    gets those lines written. It also appends to `.headwater/.gitignore` a line for \
                    each file the engine writes that this repository does not commit. It \
                    runs after the first `headwater generate`, and on \
                    a repository that is already bound it does this and nothing else"
        )]
        git: bool,
        #[arg(
            long = "git-config",
            requires = "git",
            help = "also run the two `git config` lines `--git` prints, in this clone, and then \
                    write the `info/attributes` lines that select the driver. Git takes no driver \
                    from a repository, so without this flag the lines are printed and the adopter \
                    runs them"
        )]
        git_config: bool,
        #[arg(
            long,
            help = "write the agent support Headwater ships for an agent harness: four skills \
                    under `.claude/skills/` and `.agents/skills/`, one agent under \
                    `.claude/agents/`, the hook entries in `.claude/settings.json` that call \
                    `headwater hook`, and the `headwater` MCP server in `.mcp.json`. Where \
                    the line `harness: <tool>` of `.headwater/taxonomy.yml` names one tool, only \
                    the files that tool reads are written, and `copilot-cli` gets the agent \
                    and the hook entries under `.github/` and nothing under `.claude/`. A file \
                    the step did not write is refused and never overwritten, a JSON file gains \
                    each entry it lacks and keeps every entry of yours, and a second run writes \
                    nothing. It removes each hook script that an earlier release wrote and nobody \
                    edited. On \
                    a repository that is already bound it does this and nothing else"
        )]
        harness: bool,
        #[arg(
            long = "for",
            value_name = "tool",
            value_parser = harness_selection::tool_parser(),
            requires = "harness",
            conflicts_with = "check",
            help = "write the files that one agent tool reads, and no other. The run records the \
                    tool as the line `harness: <tool>` of `.headwater/taxonomy.yml`, which every \
                    later run and `--check` read, so no later command repeats this flag. It \
                    removes each skill and agent file of an earlier run that the tool does not \
                    read, where nobody edited it"
        )]
        for_tool: Option<harness_selection::Tool>,
        #[arg(
            long,
            value_name = "dir",
            requires = "harness",
            conflicts_with_all = ["for_tool", "git", "corpus", "package"],
            help = "write the set as one agent plugin into this folder, for Claude Code and the \
                    Copilot CLI, and do nothing else. A repository that enables the plugin commits \
                    no harness file. A file that somebody edited is refused and never overwritten. \
                    With `--check`, compare the folder with this release"
        )]
        plugin: Option<String>,
        #[arg(
            long,
            requires = "harness",
            help = "write nothing, and exit 1 when a path of the harness set does not hold the \
                    bytes of this release, a JSON file of it lacks an entry, or a hook \
                    script of an earlier release is there. In a repository that enables the \
                    plugin, an absent file is no finding unless the repository selects codex"
        )]
        check: bool,
    },
    Taxonomy {
        #[command(subcommand)]
        word: Option<TaxonomyWord>,
    },
    // A verb that reads no corpus, as `releases` is. `headwater_verbs` states why it is a
    // verb at all, and what the hook contract's third term does and does not
    // forbid.
    Json {
        #[command(subcommand)]
        word: Option<JsonWord>,
    },
    // What a harness calls, and the one verb that can exit 2. `hook.rs` states
    // both.
    Hook {
        #[command(subcommand)]
        word: Option<HookWord>,
    },
    // The second verb that may read a location, and the release index is the
    // one thing it reads (HW-DR-0187). `releases.rs` holds its flags.
    Releases(releases::ReleasesArgs),
    // `headwater help <verb>`, which is a variant here rather than the
    // subcommand `clap` injects during `build()`.
    //
    // The injected one carries a copy of the whole command tree under itself —
    // `headwater help sweep plan` and forty-two more — and the dispatch table
    // carries no such command line, so `tests/verbs.rs` would either fail or
    // need an exclusion written into it. One variant with one positional adds
    // the command line #321 asks for and leaves that walk exact.
    Help {
        #[arg(
            value_name = "verb",
            help = "the verb to describe, with its second word where it takes one: \
                    `headwater help taxonomy diff`. Without one this screen is printed"
        )]
        verb: Vec<String>,
    },
    // `headwater completions <shell>`, whose operand is optional to the parser
    // for the reason every other required operand here is: a bare
    // `headwater completions` names the four shells and says where a script
    // goes, and `clap`'s missing-argument message says neither.
    Completions {
        #[arg(
            value_name = "shell",
            help = "the shell to write a script for. A name outside the four is refused with the \
                    four printed, and no script is written"
        )]
        shell: Option<Shell>,
    },
    // A first word this binary does not carry.
    //
    // It reaches the message that names every word it does carry, which is the
    // message this binary printed before the migration and the reason the
    // external form is declared at all: `clap` would otherwise say
    // `unrecognized subcommand` and name at most one near miss.
    #[command(external_subcommand)]
    Other(Vec<String>),
}

/// The shells `headwater completions` writes a script for.
///
/// # Four, where `clap_complete` offers five
///
/// `clap_complete::Shell` carries `Elvish` as well. It is not here, and the
/// reason is [the engine architecture](../../../../docs/spec/engine-architecture.md)'s own rule about the CLI grammar block: a name that block
/// declares either runs or states its wait. Clause 8 of
/// [#321](https://github.com/headwater-ai/headwater/issues/321) names four
/// shells, the grammar block names the same four, and each of the four is a
/// script this repository has run rather than a name passed through to a
/// generator. A fifth would be a name in the grammar that nothing here has
/// ever executed.
///
/// A name outside the four is refused by `clap` with the four printed, because
/// this is the value parser rather than a match arm underneath one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Shell {
    Bash,
    Zsh,
    Fish,
    Powershell,
}

impl From<Shell> for clap_complete::Shell {
    fn from(shell: Shell) -> Self {
        match shell {
            Shell::Bash => clap_complete::Shell::Bash,
            Shell::Zsh => clap_complete::Shell::Zsh,
            Shell::Fish => clap_complete::Shell::Fish,
            Shell::Powershell => clap_complete::Shell::PowerShell,
        }
    }
}

impl Shell {
    /// The name a caller types, which is the name the refusal prints.
    pub fn typed(self) -> &'static str {
        match self {
            Shell::Bash => "bash",
            Shell::Zsh => "zsh",
            Shell::Fish => "fish",
            Shell::Powershell => "powershell",
        }
    }

    /// The four, in the order a caller meets them in the help. The
    /// `clap::ValueEnum` derive writes this list from the variants, so a fifth
    /// variant is in it (HW-OBL-0172).
    pub fn all() -> &'static [Shell] {
        <Shell as clap::ValueEnum>::value_variants()
    }
}

// The second word of `json`.
#[derive(Subcommand, Debug)]
pub enum JsonWord {
    Field {
        #[arg(
            value_name = "key",
            help = "the path of steps to the member, outermost first. A step into an object \
                    is a key, and a step into an array is a decimal index counted from 0. \
                    `headwater json field tool_input file_path` reads the `file_path` member of \
                    the `tool_input` member, and `headwater json field related 0 target` reads \
                    the `target` member of the first element of `related`. Without one, the object is read and no member of it \
                    is named, which is refused"
        )]
        path: Vec<String>,
    },
    Count {
        #[arg(
            value_name = "key",
            help = "the path of steps to the array or the object whose elements are counted, \
                    outermost first, where a step into an array is a decimal index. Without one, the object on standard input is the one counted"
        )]
        path: Vec<String>,
    },
    List {
        #[arg(
            value_name = "key",
            help = "the path of steps to the array or the object whose scalars are listed, \
                    outermost first, where a step into an array is a decimal index. Without one, the object on standard input is the one listed"
        )]
        path: Vec<String>,
    },
    Quote,
    #[command(external_subcommand)]
    Other(Vec<String>),
}

// The second word of `hook`: the moment. The payload of the harness is on
// standard input and never picks it.
#[derive(Subcommand, Debug)]
pub enum HookWord {
    Intent,
    Read,
    Write,
    Touch {
        #[arg(
            value_name = "collect",
            help = "`collect` removes the record of each session that ended, and reads no \
                    payload. Without it, the path in the payload is recorded"
        )]
        collect: Option<Collect>,
    },
    Review,
    #[command(external_subcommand)]
    Other(Vec<String>),
}

/// The one word `headwater hook touch` takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Collect {
    Collect,
}

// The second word of `sweep`.
#[derive(Subcommand, Debug)]
pub enum SweepWord {
    Plan {
        #[arg(
            long,
            value_name = "path",
            help = "the slice, as a path prefix under the repository root. The whole corpus by \
                    default. Without `--governs` there is no sampling rule here: a slice this \
                    engine picked would be an unreproducible sample dressed as a reproducible one, \
                    and the plan reports its own extent instead"
        )]
        under: Option<String>,
        #[arg(
            long,
            help = "list pairs of a document and the anchor it governs, suspect pairs first and \
                    then a sample that `--seed` fixes, in place of the documents of the slice"
        )]
        governs: bool,
        #[arg(
            long,
            value_name = "n",
            requires = "governs",
            help = "the number of pairs `--governs` lists in total. 20 by default. Every suspect \
                    pair is listed, also when they are more than <n>"
        )]
        sample: Option<usize>,
        #[arg(
            long,
            value_name = "text",
            requires = "governs",
            help = "the text that orders the pairs `--governs` lists that are not suspect, so that \
                    one seed over one tree lists the same sample. The digest of the lock by default"
        )]
        seed: Option<String>,
    },
    Report {
        #[arg(
            value_name = "path",
            help = "the file an agent wrote back. `headwater sweep plan` prints the shape of it"
        )]
        path: Option<String>,
        #[arg(
            long,
            value_name = "text|json",
            help = concat!(
                "`text` is the report a person reads and the default, and `json` is the finding \
                 shape the assurance model declares with the provenance and the evidence a sweep adds. ",
                a_refusal_is_not_an_artifact!()
            )
        )]
        format: Option<String>,
        #[arg(long, conflicts_with = "format", help = JSON_BESIDE_FORMAT)]
        json: bool,
    },
    #[command(external_subcommand)]
    Other(Vec<String>),
}

// The second word of `probe`.
#[derive(Subcommand, Debug)]
pub enum ProbeWord {
    // `--delta` prints the delta of one arm or of one scenario, so it needs
    // exactly one of the two (#1774).
    #[command(group(clap::ArgGroup::new("delta_target").args(["arm", "scenario"]).multiple(false)))]
    Plan {
        #[arg(
            long,
            value_name = "regression|campaign|documentation|additive",
            help = "which tier of `.headwater/probe.yml` to plan against. A tier declares the \
                    ceiling, the session cost, the repetitions, the arms and the ablation its \
                    absent arm removes, and the plan is projected against them. A paired tier \
                    refuses a probe whose predicate names a document its own ablation removes. \
                    The `additive` tier runs one `scenario-<n>` arm for each scenario it \
                    names, and no scenario arm is held to that rule. `regression` by default"
        )]
        tier: Option<String>,
        #[arg(
            long,
            value_name = "present|absent|no-hook|no-skills|no-claude-md|mcp|scenario-<n>",
            help = "narrow the selection to one arm the tier declares. Every arm the tier \
                    declares under `arms` by default. A `scenario-<n>` arm is the additive \
                    tier's alone. \
                    An arm the tier does not declare refuses the run rather than planning \
                    another one, and the refusal names the arms the tier declares"
        )]
        arm: Option<String>,
        #[arg(
            long,
            requires = "delta_target",
            help = "plan nothing, and print how the tree of the `--arm` arm differs from the \
                    present tree, as the tier declares it: `- <path>` for each path the arm \
                    removes and `+ <path>` for each path it adds, one per line. It reads \
                    `.headwater/probe.yml` alone and loads no corpus. An arm the tier does not \
                    run is refused with status 1. With `--scenario` in place of `--arm`, it \
                    prints the delta of that scenario"
        )]
        delta: bool,
        #[arg(
            long,
            value_name = "n",
            requires = "delta",
            conflicts_with_all = ["instrument", "folds", "answer_keys"],
            help = "with `--delta`, print how the tree of scenario <n> of the additive campaign \
                    differs from the present tree, as the `layers` and `scenarios` of \
                    `.headwater/probe.yml` declare it: `- <layer> <path>` for each path it \
                    removes, `= <layer> <path>` for each path it keeps, and `+ <layer> <path>` \
                    for each path it writes from `tools/probe/arms/<layer>/`, one per line. \
                    Scenario 0 is plain code and removes the path of every layer. It reads \
                    `.headwater/probe.yml` alone and loads no corpus. A scenario the file does \
                    not declare is refused with status 1"
        )]
        scenario: Option<u32>,
        #[arg(
            long,
            conflicts_with = "delta",
            help = "plan nothing, and print each path of the `instrument` sequence of \
                    `.headwater/probe.yml`, one per line: the paths every arm of every tier \
                    removes. It reads `.headwater/probe.yml` alone and loads no corpus. A \
                    declaration it cannot read is refused with status 1 and prints no path"
        )]
        instrument: bool,
        #[arg(
            long,
            conflicts_with_all = ["delta", "instrument", "answer_keys"],
            help = "plan nothing, and print each path of the `folds` sequence of \
                    `.headwater/probe.yml`, one per line: the files outside `docs/` that name a \
                    probe and state no answer, which the seal keeps. It reads \
                    `.headwater/probe.yml` alone and loads no corpus. A declaration it cannot \
                    read is refused with status 1 and prints no path"
        )]
        folds: bool,
        #[arg(
            long,
            conflicts_with_all = ["delta", "instrument", "folds", "answer_keys"],
            help = "plan nothing, and print each command oracle that the `oracles` mapping of \
                    `.headwater/probe.yml` declares, as tab-separated lines: \
                    `<name>\tparser\t<parser>`, `<name>\tcommand\t<command>`, one \
                    `<name>\tpath\t<pattern>` for each pattern, and one `<name>\thold\t<path>` \
                    for each file the grading copy keeps. It reads `.headwater/probe.yml` alone \
                    and loads no corpus. A declaration it cannot read is refused with status 1 \
                    and prints no line"
        )]
        oracles: bool,
        #[arg(
            long,
            value_name = "probe",
            conflicts_with_all = ["delta", "instrument"],
            help = "plan nothing, and print each answer key that the `answer_keys` mapping of \
                    `.headwater/probe.yml` declares for the probe, one path per line: the \
                    documents the seal removes. A probe with no key prints nothing. It reads \
                    `.headwater/probe.yml` alone and loads no corpus. A declaration it cannot \
                    read is refused with status 1 and prints no path"
        )]
        answer_keys: Option<String>,
        #[arg(
            long,
            value_name = "name",
            help = "narrow the selection to one probe category, by the name this engine declares \
                    for it. Every category by default, a name outside the closed set is refused \
                    with the set printed, and a category no probe of this corpus carries is \
                    refused rather than planned as a run of nothing"
        )]
        category: Option<String>,
        #[arg(
            long,
            value_name = "name",
            conflicts_with = "category",
            help = "narrow the selection to the probes of one set that `sets` in \
                    `.headwater/probe.yml` declares, across categories. A set the file does not \
                    declare is refused, and so is a set that names an identifier no probe \
                    document carries. It is refused beside `--category`"
        )]
        set: Option<String>,
        #[arg(
            long,
            value_name = "slug",
            help = "narrow the selection to the probes whose `action` facet is this canonical \
                    action of HW-DR-0112. The closed set is the one the taxonomy declares for \
                    `action`, a value outside it is refused with the set printed, and an action \
                    no probe of this corpus carries is refused rather than planned as a run of \
                    nothing"
        )]
        action: Option<String>,
        #[arg(
            long,
            value_name = "name",
            help = "narrow the selection to the probes whose `moments` list holds this hook \
                    moment as one item. The closed set is the one the taxonomy declares for \
                    `moments`, a value outside it is refused with the set printed, and a moment \
                    no probe of this corpus passes is refused rather than planned as a run of \
                    nothing"
        )]
        moment: Option<String>,
        // Zero is the default and it is a value like any other. The seed is
        // the caller's, so a run that states none states zero, and a run that
        // repeats a seed repeats a selection.
        //
        // It is a member of the run identity and not an input to the selection.
        // `crates/probe/src/plan.rs` records it and prints it, and the selection
        // is every declared probe, narrowed by category and sorted by
        // identifier. AI integration (docs/spec/ai-integration.md) asks for deterministic rotation and this engine
        // implements none, so the help says that rather than implying a draw.
        #[arg(
            long,
            value_name = "n",
            default_value_t = 0,
            help = "the rotation seed, which is a member of the run identity AI integration declares. It \
                    is the caller's number: a run that states none states zero, and it is \
                    recorded as stated. No selection is drawn from it — every declared probe is \
                    selected — so it identifies a run rather than choosing one"
        )]
        seed: u64,
        #[arg(
            long,
            value_name = "probe",
            help = "leave one probe out of the selection, by its identifier. Repeat it for more \
                    than one. The selection digest is taken after the exclusion, so it states \
                    the run that happens, and an identifier the selection does not hold is \
                    refused rather than ignored"
        )]
        exclude: Vec<String>,
        #[arg(
            long,
            value_name = "n",
            help = "run fewer repetitions than the tier declares, for a pilot of the same \
                    selection and arms. It may only lower the count: a higher one is refused, \
                    because spending more is a change to `.headwater/probe.yml` that a person \
                    makes"
        )]
        repetitions: Option<u32>,
    },
    Record {
        #[arg(
            value_name = "path",
            help = "the transcript a recorder wrote. `headwater probe plan` prints the run \
                    identity it has to carry"
        )]
        path: Option<String>,
    },
    Grade {
        #[arg(
            value_name = "path",
            help = "the transcript a recorder wrote. It is graded against the probes this corpus \
                    declares, re-derived here rather than taken from the transcript"
        )]
        path: Option<String>,
    },
    Compare {
        #[arg(
            value_name = "treated",
            help = "the transcript of the treated run. Both transcripts are graded as `probe \
                    grade` grades one, and each difference is the treated rate minus the control \
                    rate"
        )]
        treated: Option<String>,
        #[arg(
            value_name = "control",
            help = "the transcript of the control run, graded the same way"
        )]
        control: Option<String>,
    },
    Stale,
    #[command(external_subcommand)]
    Other(Vec<String>),
}

// The second word of `taxonomy`.
#[derive(Subcommand, Debug)]
pub enum TaxonomyWord {
    Validate,
    Resolve {
        #[arg(
            long,
            help = "write nothing and exit non-zero when what is committed is not what a run \
                    produces. It reads the taxonomy sources, so it answers whether the lock is \
                    current"
        )]
        check: bool,
    },
    Audit {
        #[arg(
            long,
            value_name = "date",
            value_parser = a_date,
            help = "the date a staleness reading and a dwell reading are taken at, as \
                    `YYYY-MM-DD`. Defaults to today, and two audits of one tree at one date write \
                    the same bytes"
        )]
        now: Option<Date>,
        #[arg(
            long,
            help = "append this run's adoption reading to `.headwater/adoption.jsonl`. Without it \
                    the verb writes nothing. A reading the store already holds at this lock and \
                    this date is not appended twice, so two recorded audits of one tree at one \
                    date still write the same bytes"
        )]
        record: bool,
        #[arg(long, help = JSON_ALONE)]
        json: bool,
    },
    Publish {
        #[arg(
            long,
            value_name = "name",
            help = "the package to publish. The one this repository's own declaration takes, by \
                    default, because a publisher usually publishes what it also consumes. Refused \
                    together with `--from`, which names the same thing by its directory instead"
        )]
        package: Option<String>,
        #[arg(
            long,
            value_name = "dir",
            help = "read the manifest at this directory directly, bypassing the lookup by name \
                    under `.headwater/packages/` that `--package` drives. For a repository that both \
                    publishes a package and consumes it: `taxonomy vendor` refuses to install over \
                    a directory that carries no release record, so a maintained source cannot sit \
                    where its own artifact would be installed. This reads it from wherever it \
                    actually sits instead"
        )]
        from: Option<PathBuf>,
        #[arg(
            long,
            value_name = "name-or-dir",
            help = "derive and publish an assembly as one flattened package with no runtime \
                    bundle selection. A name reads the recipe under the source package, with the \
                    same source selection as `--package` or `--from`. A path reads a recipe \
                    directory outside the package, which pins its source by `from.digest`"
        )]
        assembly: Option<String>,
        #[arg(
            long,
            value_name = "dir",
            help = "where to write the artifact. The directory must be empty or absent, because a \
                    published artifact is every file under its root and a stray one would be a \
                    member the publisher never shipped. A run that cannot finish leaves it as it \
                    found it, so a second run meets the same precondition the first one did"
        )]
        out: Option<PathBuf>,
        #[arg(
            long,
            help = "remove what a publish killed part-way left at `--out`, and publish in the \
                    same run. It removes one state and nothing else: files at `--out` with no \
                    release record, beside a `<out>~staging` directory holding both the files a \
                    publish writes there to say it could not move the artifact into place and is \
                    writing into `--out` one file at a time. Only a killed publish leaves those \
                    two together, and the second one names the output path it was writing. A \
                    directory holding anything else, and an `--out` that carries a release \
                    record, are left exactly as they are and the publish refuses as it does \
                    without this flag"
        )]
        clear_killed: bool,
        #[arg(
            long,
            help = "write nothing, and exit 1 when the vendored copy under `.headwater/packages/` \
                    is not what a fresh publish of the source at `--from` produces. It publishes \
                    into a private directory outside the tree, removes it, and names each member \
                    that moved. For a repository that maintains a package and also consumes it, \
                    so that a source changed without a republish fails a gate. Needs `--from`, \
                    and is refused with `--out`, `--package`, `--assembly`, `--clear-killed` and \
                    `--json`"
        )]
        check: bool,
        #[arg(long, help = JSON_ALONE)]
        json: bool,
    },
    Vendor {
        #[arg(
            value_name = "dir-or-location",
            help = "the directory of an artifact somebody already fetched, or the https:// \
                    location of a published artifact zip, which this verb fetches through \
                    `headwater-fetch`, a crate nothing in the checking loop links (HW-DR-0075). \
                    With no argument, it fetches the `taxonomy.location` of \
                    `.headwater/taxonomy.yml`. \
                    A fetch waits at most 10 s for a connection to open and at most 30 s for the \
                    whole download, redirects included, and exits 1 past either bound"
        )]
        path: Option<String>,
        #[arg(
            long,
            value_name = "digest",
            help = "the digest to check the artifact against. It defaults to `taxonomy.digest` in \
                    `.headwater/taxonomy.yml`, and the verb refuses when neither is there. A pin \
                    the engine took from the artifact in front of it would be a pin against itself"
        )]
        expect: Option<String>,
    },
    Diff {
        #[arg(
            value_name = "dir",
            help = "the directory of an artifact somebody already fetched. This verb opens no \
                    socket, so it takes a path and never a location"
        )]
        path: Option<String>,
        #[arg(
            long,
            value_name = "version",
            help = "the version the artifact is expected to be, written as a version or as a \
                    range: `4.0.0`, or `>=4 <5` with the quoting your shell needs. This verb \
                    fetches nothing, so the directory decides which artifact is compared and this \
                    flag holds it to what the caller meant. It is read by the one range reader \
                    the engine has, which is what reads `requires_engine`"
        )]
        to: Option<String>,
        #[arg(
            long,
            value_name = "date",
            value_parser = a_date,
            help = "the date to evaluate against, as `YYYY-MM-DD`. Defaults to today"
        )]
        now: Option<Date>,
        #[arg(
            long,
            help = "write the same measurement as one JSON document on standard output. A \
                    refusal still writes no document, and a candidate that did not resolve \
                    writes one and exits 1"
        )]
        json: bool,
    },
    Migrate {
        #[arg(
            value_name = "dir",
            help = "the directory of an artifact somebody already fetched. This verb opens no \
                    socket, so it takes a path and never a location"
        )]
        path: Option<String>,
        #[arg(
            long,
            value_name = "version",
            help = "the version the artifact is expected to be, written as a version or as a \
                    range: `4.0.0`, or `>=4 <5` with the quoting your shell needs"
        )]
        to: Option<String>,
        #[arg(
            long,
            help = "write the files each step names. Without it every file each step would write \
                    is reported and nothing is written"
        )]
        apply: bool,
        #[arg(
            long,
            value_name = "date",
            value_parser = a_date,
            help = "the date to evaluate against, as `YYYY-MM-DD`. Defaults to today"
        )]
        now: Option<Date>,
        #[arg(
            long,
            help = "write the same plan as one JSON document on standard output. A refusal \
                    still writes no document, and neither does a run that prints its plan and \
                    then refuses"
        )]
        json: bool,
    },
    Graph {
        #[arg(
            long,
            value_enum,
            default_value_t,
            help = "which drawing to print. `concrete` draws the concrete kinds, the anchors and \
                    the relations between them. `abstract` draws each abstract kind, the kinds \
                    declared under it and the relations that name it, which `concrete` leaves out"
        )]
        view: crate::taxonomy_graph::View,
        #[arg(
            long,
            help = "add a key that draws each shape and each edge style the drawing uses, and \
                    names the family each edge color stands for"
        )]
        legend: bool,
    },
    Kinds {
        #[arg(
            long,
            help = "write the same content as one JSON document, which is what the MCP `kinds` \
                    tool returns as its structured content"
        )]
        json: bool,
    },
    #[command(external_subcommand)]
    Other(Vec<String>),
}

/// The command tree this binary parses with, and the one every reader takes.
///
/// [`Cli::command`] is the derived half and carries the grammar alone. This
/// function is what puts the words on it, and every word it puts there comes
/// out of [`headwater_verbs::VERBS`]: the group headings and the one-line
/// summary of the first screen, the long description a verb prints for itself,
/// and the same pair for each second word.
///
/// `main` prints help through this and `tests/verbs.rs` walks it, so a reader
/// of the help and a reader of the test meet the same tree. A caller that used
/// [`Cli::command`] directly would meet a tree with no prose on it at all.
pub fn command() -> Command {
    command_at(paint::width())
}

/// The same tree, laid out at a width the caller states.
///
/// Every string it carries is folded to `width` before `clap` sees it, and
/// `clap` folds nothing, so this number and the strings are the whole of the
/// layout. [`command`] is this at [`paint::WIDTH`] unless the command line
/// carries `--wide`.
pub fn command_at(width: usize) -> Command {
    command_in(width, paint::stdout_color())
}

/// The same tree again, at a width and in a color mode the caller states.
///
/// [`command_at`] is this with the mode read off standard output, which is the
/// only place that reading happens. A caller that states the mode gets a tree
/// whose help renders the same bytes wherever it runs, which is what a test and
/// a completion script both need: `main`'s `completions` states
/// [`paint::ColorMode::Plain`], and `tests/width.rs` renders both modes and
/// compares them.
pub fn command_in(width: usize, mode: paint::ColorMode) -> Command {
    let mut root = Cli::command()
        .about(format!(
            "{} — {}",
            headwater_verbs::BINARY,
            headwater_verbs::TAGLINE
        ))
        // The choice and the palette are set together and from one mode. The
        // choice alone would turn on `clap`'s own bold-and-underline defaults,
        // which `HW-DR-0045` does not rule on; the palette alone would be
        // stripped at write time by the `Never` the derive declares. See
        // `paint::color_choice` for why this is never `ColorChoice::Auto`.
        .color(paint::color_choice(mode))
        .styles(paint::help_styles(mode))
        .help_template(first_screen(width, mode));
    for verb in headwater_verbs::VERBS {
        // A name the derive does not carry is skipped rather than added.
        //
        // `Command::mut_subcommand` panics on a name it cannot find, and
        // `Command::subcommand` would put a command in the tree with no variant
        // behind it and nothing to dispatch to. Either one would answer a
        // discrepancy between the table and the parser here, where a caller
        // running `--help` meets it. It is answered in
        // `engine/crates/cli/tests/verbs.rs` instead, which walks this tree
        // against the table in both directions and prints the command lines that
        // are on one side and not the other.
        if root.find_subcommand(verb.name).is_some() {
            root = root.mut_subcommand(verb.name, |one| described(one, verb, width, mode));
        }
    }
    paint::painted(root, width)
}

/// The command line this process was started with, parsed through [`command`].
///
/// `Cli::parse` and `Cli::try_parse` build their own tree out of the derive
/// alone, which carries the grammar and none of the words. A binary that parsed
/// through one tree and printed help out of another would answer `--help` from
/// a command nothing had described, which is the state this returned before the
/// words were put on it. One entry point is what keeps the two the same tree.
pub fn parsed() -> Result<Cli, clap::Error> {
    let matches = command().try_get_matches()?;
    if let Some(message) = a_width_for_a_run_that_lays_nothing_out(&matches) {
        return Err(clap::Error::raw(
            clap::error::ErrorKind::ArgumentConflict,
            message,
        ));
    }
    Cli::from_arg_matches(&matches)
}

/// `--wide` on a run that lays nothing out, which is a run it would do nothing
/// in.
///
/// # The rule was wider than clause 12 asked, and it has narrowed
///
/// Clause 12 of [#321](https://github.com/headwater-ai/headwater/issues/321)
/// asks that `--wide` be refused alongside `--format json|sarif|markdown`. The
/// rule here was wider than that: it refused **every** run that printed no help,
/// because the flag laid out the help and laid out nothing else, and
/// `headwater check --wide --format text` would have been as inert as
/// `--format json` and would have said so to nobody. The doc comment recorded
/// that the refusal would narrow to the machine formats when a report gained a
/// layout.
///
/// [#340](https://github.com/headwater-ai/headwater/issues/340) gave it one, and
/// this is the narrowing. The text report of `headwater check` is laid out by
/// `headwater_check::fill` at the width `paint::width` states, so `--wide` is
/// answered there rather than refused. Every other run that lays nothing out is
/// still refused, and the machine formats are still named by name: this
/// repository has two open issues about flags accepted and silently ignored —
/// [#337](https://github.com/headwater-ai/headwater/issues/337) and
/// [#338](https://github.com/headwater-ai/headwater/issues/338) — and a third
/// would have been this one.
///
/// # Why the predicate names a verb and not a format
///
/// "The format is `text`" is not the test. `headwater capture --format text`
/// exists and lays nothing out, and so does every other verb that prints text
/// nobody folded. What is laid out is the report of one verb, so the check names
/// that verb and the absence of a machine format on it.
///
/// # Why it reads two flags for one format
///
/// A machine format reaches this verb under two names. `--format json` is a
/// value, `--json` is a boolean, and
/// [HW-DR-0033](../../../../docs/decisions/0033-q33-whether-the-command-line-is-derived-and-who-a-flag-belongs-to.md)
/// rules that the two are one target under two spellings. A predicate that read
/// `format` alone would answer `check --wide --json` and let the width flag do
/// nothing, which is the exact defect the paragraph above says a third issue
/// would have been about. **Whenever a refusal narrows, every spelling of the
/// thing it narrows on has to be enumerated**, and `tests/width.rs` carries a
/// row for each.
///
/// # Why reaching this function is already the test
///
/// `clap` answers `--help` inside `try_get_matches` and returns before this
/// runs, so a run that printed help never arrives here. The one route that
/// prints help and does arrive is `headwater help <verb>`, which is a verb of
/// this binary rather than a flag, and it is the one command the check lets
/// through.
///
/// The `format` value is read off the matches rather than off the parsed
/// `Verb`, so every verb that declares one is named by the same two lines and a
/// verb that gains one later is named without an edit.
fn a_width_for_a_run_that_lays_nothing_out(matches: &clap::ArgMatches) -> Option<String> {
    let mut leaf = matches;
    while let Some((_, inner)) = leaf.subcommand() {
        leaf = inner;
    }
    if leaf.try_get_one::<bool>("wide").ok().flatten() != Some(&true) {
        return None;
    }
    if matches.subcommand_name() == Some("help") {
        return None;
    }
    let format = leaf.try_get_one::<String>("format").ok().flatten();
    // `--json` is the second spelling of `--format json`, and it is a boolean of
    // its own rather than a value of `format`. A predicate that read `format`
    // alone would let `check --wide --json` through with the flag doing nothing,
    // which is the defect this whole refusal exists to prevent. HW-DR-0033 rules
    // that the two names reach one target, so every reader of one reads both.
    let json = leaf.try_get_one::<bool>("json").ok().flatten() == Some(&true);
    // The one report this binary lays out at a width. `check` with no format
    // named, in either spelling, writes text.
    let laid_out = matches.subcommand_name() == Some("check")
        && !json
        && matches!(format.map(String::as_str), None | Some("text"));
    if laid_out {
        return None;
    }
    let says = match format.filter(|value| value.as_str() != "text") {
        Some(format) => format!("`--format {format}` writes an artifact that nothing lays out"),
        None if json => "`--json` writes an artifact that nothing lays out".to_string(),
        None => "this run lays nothing out".to_string(),
    };
    Some(format!(
        "`--wide` says how wide the help and the report of `{0} check` are laid out, and {says}. A \
         run carrying it would carry one flag that does nothing, so it is refused rather than run. \
         The runs it widens are `{0} --wide --help`, `{0} <verb> --wide --help`, `{0} --wide help \
         <verb>` and `{0} check --wide`",
        headwater_verbs::BINARY
    ))
}

/// One verb of the tree, with the words the table carries for it.
fn described(
    command: Command,
    verb: &headwater_verbs::Verb,
    width: usize,
    mode: paint::ColorMode,
) -> Command {
    let mut one = command.about(verb.description);
    if !verb.words.is_empty() {
        one = one.help_template(second_words(verb, width, mode));
        for word in verb.words {
            if one.find_subcommand(word.name).is_none() {
                continue;
            }
            one = one.mut_subcommand(word.name, |inner| inner.about(word.description));
        }
    }
    one
}

/// The column the second field of a printed list starts at.
const COLUMN: usize = 15;

/// The template `headwater --help` renders.
///
/// The literal parts of a `clap` template are written out as they stand, and
/// only the `{…}` tags are rendered, so this is where the layout of the first
/// screen is decided rather than in a `write!` somewhere else. `{subcommands}`
/// is deliberately absent: `clap` renders one flat list and the screen this
/// builds is grouped, and the groups come off
/// [`headwater_verbs::groups`] in the order the table first names each one.
/// `{options}` is absent for the same kind of reason: `clap` renders the whole
/// description of every global flag, and this screen prints the one-line summary
/// [`GLOBALS`] declares beside each of them.
///
/// The examples are the one part of this screen that no earlier version of the
/// binary carried. #321 measured the old help and found no example anywhere in
/// its 25,415 bytes, so these are written rather than recovered, and each one
/// is a command line that runs.
fn first_screen(width: usize, mode: paint::ColorMode) -> String {
    // `{about}` is dropped rather than kept beside the masthead: the two say
    // the same tagline, and `HW-DR-0045`'s masthead is printed separately, by
    // plain I/O, before this template is ever reached — never embedded in it.
    //
    // A literal ANSI escape sequence placed in a `clap` help template does
    // not survive `print_help()` under `ColorChoice::Never`: `clap_builder`
    // strips it regardless of the real stream's terminal state, proven with a
    // minimal reproduction against this workspace's exact `clap` version
    // before this comment was written. `ColorChoice::Always` keeps the bytes,
    // but also turns on `clap`'s own default styling of `Usage:` and every
    // other element it recognizes, which is color this decision never rules
    // on. So the masthead is not this template's problem: `wants_root_help`
    // in `main.rs` decides when to print it, with `paint::banner`, entirely
    // outside `clap`'s own writer.
    let mut out = format!(
        "{{usage-heading}} {{usage}}\n\n{}:\n",
        paint::paint(paint::Role::Heading, "Examples", mode)
    );
    for (line, says) in [
        (
            "headwater check --strict",
            "run the checks, and fail on an error",
        ),
        (
            "headwater route \"add rate limiting\"",
            "the documents that govern a task",
        ),
        (
            "headwater explain HW-DR-0033",
            "why a document is the kind it is",
        ),
        (
            "headwater new decision --title \"Adopt an overlay\"",
            "scaffold a document of a kind",
        ),
        (
            "headwater help taxonomy diff",
            "the long description of one verb",
        ),
    ] {
        // The command line and what it does are stacked rather than columned.
        // The longest of the five is 48 columns, so a column wide enough to
        // hold it leaves 26 for a description and every one of the five is
        // longer than that. Two lines each is what 80 columns buys.
        out.push_str(&format!("  {line}\n"));
        out.push_str(&paint::fold_indented(says, width, 6));
    }
    // A group heading is a section heading and a verb name is a verb name, so
    // both take the role `HW-DR-0045` gives them and neither invents one. They
    // are painted here rather than through `clap`'s `Styles`, because this
    // screen is a template written by this crate and `clap` renders a template's
    // literal text without knowing what any of it is. Under
    // `paint::ColorMode::Plain` both calls return the byte for byte string this
    // template carried before the palette reached it.
    for group in headwater_verbs::groups() {
        out.push_str(&format!(
            "\n{}:\n",
            paint::paint(paint::Role::Heading, group, mode)
        ));
        for verb in headwater_verbs::VERBS
            .iter()
            .filter(|one| one.group == group)
        {
            out.push_str(&paint::painted_row(
                verb.name,
                verb.summary,
                COLUMN,
                width,
                paint::Role::Verb,
                mode,
            ));
        }
    }
    // The global flags are rendered here for the reason the verbs above are.
    //
    // `{options}` renders the whole description of every one of them, which is
    // twenty-five lines of paragraph on the one screen an adopter meets first
    // and none of it helps a reader choose a verb. `HW-DR-0042` holds this
    // screen to one line per entry, so the summary of each flag is printed here
    // and the description stays where `clap` already puts it, on all 32 verb
    // pages.
    //
    // The column is derived rather than written down. `paint::row` indents by
    // two and leaves what is left of the column to the name, so a column
    // narrower than the longest name overruns `width` on the first line of that
    // row. `COLUMN` above is `2 + 11 + 2`, which is the longest verb name and
    // the gutter this screen keeps between the two fields; the longest flag name
    // is `--root <path>` at thirteen, so this is the same arithmetic on a longer
    // name rather than a second discipline.
    let longest = GLOBALS
        .iter()
        .map(|one| one.name.chars().count())
        .max()
        .unwrap_or(0);
    let at = 2 + longest + 2;
    out.push_str(&format!(
        "\n{}:\n",
        paint::paint(paint::Role::Heading, "Global flags", mode)
    ));
    for one in GLOBALS {
        out.push_str(&paint::painted_row(
            one.name,
            one.summary,
            at,
            width,
            paint::Role::Path,
            mode,
        ));
    }
    out.push('\n');
    out.push_str(&paint::fold_indented(
        &format!(
            "Run `{0} help <verb>` for the long description of one verb, or `{0} <verb> --help`.",
            headwater_verbs::BINARY
        ),
        width,
        0,
    ));
    out
}

/// The template a verb with second words renders.
///
/// The same argument as [`first_screen`]: `clap`'s own subcommand list would
/// print each second word's `about`, which is its long description here, so a
/// caller who typed `headwater sweep` to find out what `plan` is would meet
/// both descriptions in full. This prints the summary the table carries and
/// names where the long one is.
fn second_words(verb: &headwater_verbs::Verb, width: usize, mode: paint::ColorMode) -> String {
    let mut out = String::from("{about}\n\n{usage-heading} {usage}\n\nSecond words:\n");
    for word in verb.words {
        out.push_str(&paint::painted_row(
            word.name,
            word.summary,
            COLUMN,
            width,
            paint::Role::Verb,
            mode,
        ));
    }
    out.push_str("\nFlags:\n{options}\n\n");
    out.push_str(&paint::fold_indented(
        &format!(
            "Run `{} help {} <word>` for the long description of one.",
            headwater_verbs::BINARY,
            verb.name
        ),
        width,
        0,
    ));
    out
}

/// A date the engine compares against, as `YYYY-MM-DD`.
fn a_date(text: &str) -> Result<Date, String> {
    Date::parse(text).ok_or_else(|| "a date written `YYYY-MM-DD`".to_string())
}

/// The same date, kept as the caller wrote it.
///
/// `export --at` puts the value into an artifact rather than comparing it, so
/// it is checked here and carried on unparsed.
fn a_date_as_written(text: &str) -> Result<String, String> {
    a_date(text).map(|_| text.to_string())
}

/// A pointer budget, which is a count and never zero.
fn a_budget(text: &str) -> Result<usize, String> {
    match text.parse::<usize>() {
        Ok(value) if value > 0 => Ok(value),
        _ => Err("a whole number above zero".to_string()),
    }
}

/// `<left>=<right>`, with neither half empty.
///
/// `--relates supersedes=HW-DR-0007` and `--facet probe_category=discovery` are
/// the two callers, and `clap` prints the flag it was refusing in front of
/// whatever this returns.
fn a_pair(text: &str) -> Result<(String, String), String> {
    match text.split_once('=') {
        Some((left, right)) if !left.is_empty() && !right.is_empty() => {
            Ok((left.to_string(), right.to_string()))
        }
        _ => Err(
            "`<left>=<right>`, as in `--relates supersedes=HW-DR-0007` or \
                  `--facet probe_category=discovery`"
                .to_string(),
        ),
    }
}

/// What a caller reads when `clap` refuses a command line.
///
/// `clap` renders a refusal as the message, then a usage block, then a line
/// telling the caller to try `--help`. Two of those three are the grammar and a
/// pointer to it, and [#306](https://github.com/headwater-ai/headwater/issues/306)
/// already settled what this binary does with both: a refusal names where the
/// grammar is rather than reprinting it, and the pointer names the binary so a
/// caller can paste it. So the message is what is taken here, with any `tip:`
/// line under it, and `fail` supplies the prefix and the pointer.
///
/// The message text is `clap`'s, which is the whole reason for taking the
/// crate: it names the offending word, and it enumerates the legal values of a
/// flag that has a closed set. A word that can be a signed address is not named
/// (#2735).
pub fn headline(error: &clap::Error) -> String {
    let rendered = vendor_argument::refused_by_the_parser(error);
    let head: Vec<String> = rendered
        .lines()
        .take_while(|line| !line.starts_with("Usage:") && !line.starts_with("For more information"))
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| line.strip_prefix("error: ").unwrap_or(line).to_string())
        .collect();
    match head.is_empty() {
        true => rendered.split_whitespace().collect::<Vec<_>>().join(" "),
        false => head.join("\n"),
    }
}

#[cfg(test)]
mod tests {
    use super::{a_budget, a_date, a_pair, command, headline, Cli};
    use clap::{CommandFactory, Parser};

    #[test]
    fn the_declared_parse_is_a_command_clap_can_build() {
        Cli::command().debug_assert();
        command().debug_assert();
    }

    #[test]
    fn a_value_a_flag_cannot_take_is_named_rather_than_defaulted() {
        assert!(a_date("2026-13-45").is_err());
        assert!(a_date("2026-01-01").is_ok());
        assert!(a_budget("0").is_err());
        assert!(a_budget("x").is_err());
        assert_eq!(a_budget("3"), Ok(3));
        assert!(a_pair("nope").is_err());
        assert!(a_pair("=right").is_err());
        assert!(a_pair("left=").is_err());
        assert_eq!(
            a_pair("supersedes=HW-DR-0007"),
            Ok(("supersedes".to_string(), "HW-DR-0007".to_string()))
        );
    }

    /// The refusal a caller reads carries the message and never the usage block.
    ///
    /// The marker is `--root <path>`, which is a line of the help body and of no
    /// refusal. `engine/crates/cli/tests/wiring.rs` holds the same marker over
    /// the running binary; this holds it over the string this function returns,
    /// where a failure names the line rather than a process.
    #[test]
    fn a_refusal_carries_the_message_and_not_the_grammar() {
        let error = Cli::try_parse_from(["headwater", "check", "--nonsense"])
            .expect_err("`--nonsense` is not a flag `check` reads");
        let headline = headline(&error);
        assert!(
            headline.contains("--nonsense"),
            "the refusal names the offending word: {headline}"
        );
        assert!(
            !headline.contains("--root <path>"),
            "the refusal does not reprint the grammar: {headline}"
        );
        assert!(
            !headline.contains("Usage:"),
            "the refusal does not reprint the usage block: {headline}"
        );
        assert!(
            !headline.contains("For more information"),
            "the pointer is `fail`'s and is written once: {headline}"
        );
    }

    /// A flag of another verb is refused rather than accepted and ignored.
    ///
    /// This is the reversal HW-DR-0033 records, at the parse rather than at the
    /// exit status.
    #[test]
    fn a_flag_of_another_verb_does_not_reach_this_one() {
        assert!(Cli::try_parse_from(["headwater", "check", "--level", "L0"]).is_err());
        assert!(Cli::try_parse_from(["headwater", "conformance", "--level", "L0"]).is_ok());
        assert!(Cli::try_parse_from(["headwater", "sweep", "report", "f", "--strict"]).is_err());
        assert!(Cli::try_parse_from(["headwater", "check", "--strict"]).is_ok());
    }

    /// `--root` is the one flag every verb reads, so it is the one flag declared
    /// global. A global flag is a declaration per flag, which is the opposite of
    /// the namespace that admitted all of them everywhere.
    #[test]
    fn the_corpus_flag_reaches_every_verb_from_either_side_of_it() {
        for arguments in [
            ["headwater", "check", "--root", "/tmp"],
            ["headwater", "--root", "/tmp", "check"],
        ] {
            let cli = Cli::try_parse_from(arguments).expect("`--root` is global");
            assert_eq!(cli.root.as_deref(), Some(std::path::Path::new("/tmp")));
        }
    }

    /// The `--top` default of `neighbors` lives in the parser alone
    /// (HW-OBL-0132). `main.rs` takes the parsed `usize` and states no default,
    /// and the help prints the parser's own value, so neither can drift from it.
    #[test]
    fn the_neighbors_top_default_is_the_parser_s_and_the_help_prints_it() {
        let cli = Cli::try_parse_from(["headwater", "neighbors", "x"]).expect("it parses");
        match cli.verb {
            Some(super::Verb::Neighbors { top, .. }) => assert_eq!(top, 10),
            other => panic!("`neighbors x` parsed as {other:?}"),
        }
        let help = Cli::command()
            .find_subcommand_mut("neighbors")
            .expect("the verb is declared")
            .render_long_help()
            .to_string();
        assert!(help.contains("[default: 10]"), "{help}");
    }
}
