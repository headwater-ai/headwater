// SPDX-License-Identifier: Apache-2.0
//! How the plugin finds the build of the engine that a repository pins
//! (#2986).
//!
//! `docs/interfaces/headwater-hook.md` is the contract, under "The folder of
//! engine builds". A person keeps builds side by side in one folder, and the
//! hook entries and the MCP server of the plugin take one of them by the keys
//! `engine` and `engine_label` of the declaration.
//!
//! **A pin is compared and never a path.** The declaration can come from
//! anybody. So the shell lists the names that are in the folder, the program
//! compares each name with the pin, and the path that runs is made of a name
//! that was listed. The text of the pin reaches no path and no command line.
//!
//! **No `${` stands in [`SELECT`].** Claude Code and the Copilot CLI replace
//! `${name:-default}` in an argument of `.mcp.json` before `sh` reads it, and
//! [`server_line`] is such an argument. No `\\` stands there either, because the
//! `sh` of Git for Windows makes it one `\` in an argument.
//!
//! **The program is a file of the plugin and not text of a command.** The `sh`
//! of Git for Windows cuts an argument that a program of Windows gives it at
//! about 8,190 bytes, and an entry that holds the program is longer. Git can
//! give the file the line ends of Windows, which not every `awk` takes, so each
//! command reads it through `tr`.

use crate::harness::{READ_SOURCE, SOURCE_KEY_TEXT};

/// The path of [`PROGRAM`] in the plugin. [`SELECT`] and [`PIN`] read it below
/// `hw_hooks`, and a file that is absent selects nothing.
pub const PROGRAM_FILE: &str = "hooks/engine.awk";

/// The program of `awk` that reads the pin.
///
/// `HW_FILE` is the declaration. With `HW_ASK=build` it prints the path of one
/// build below the folder, from the names in `HW_LABELS` and `HW_VERSIONS`, or
/// nothing. With `HW_ASK=pin` it prints nothing where the declaration states
/// no pin, or one word, a space and the pin as text that a JSON string can
/// hold. The word opens with one of three letters:
///
/// - `n` where the range reads and `HW_VERSION` is outside it
/// - else `x` where a stated key does not read
/// - else `y`
///
/// A `-` comes next where the folder gives no build for the stated label. Then,
/// after `x` and `y`, come a `=` and the label where the label reads, because
/// [`compared`] asks the engine for its own. A label holds no `=`.
///
/// The functions from `blank` to `compare` are those of `satisfies` in
/// `site/install.sh`, and `engine/crates/resolve/tests/engine-ranges.tsv`
/// holds this copy too.
pub const PROGRAM: &str = r#"# How the hooks and the MCP server of the plugin find the engine build that a
# repository pins. `headwater init --harness --plugin` writes this file.
function blank(s, i) {
    for (i = 1; i <= nblanks; i++) gsub(blanks[i], " ", s);
    return s;
}
function trim(s) {
    s = blank(s);
    sub(/^ +/, "", s);
    sub(/ +$/, "", s);
    return s;
}
function part(s) {
    s = "" s;
    if (s !~ /^[+]?[0-9]+$/) return "";
    sub(/^[+]/, "", s);
    sub(/^0+/, "", s);
    if (s == "") s = "0";
    if (length(s) > 20 || (length(s) == 20 && s > "18446744073709551615")) return "";
    return s;
}
function parse(v, out) {
    v = trim(v);
    out["pre"] = 0;
    if (v == "") return 0;
    return numbers(v, out) || semver(v, out);
}
function identifiers(s, pre, out, n, p, i) {
    n = split(s, p, ".");
    if (n == 0) return 0;
    for (i = 1; i <= n; i++) {
        if (("" p[i]) !~ /^[0-9A-Za-z-]+$/) return 0;
        if (!pre) continue;
        if (("" p[i]) ~ /^0[0-9]+$/) return 0;
        out["pre", i] = "" p[i];
    }
    if (pre) out["pre"] = n;
    return 1;
}
function semver(v, out, i, p) {
    i = index(v, "+");
    if (i) {
        if (!identifiers(substr(v, i + 1), 0, out)) return 0;
        v = substr(v, 1, i - 1);
    }
    i = index(v, "-");
    if (i) {
        if (!identifiers(substr(v, i + 1), 1, out)) return 0;
        v = substr(v, 1, i - 1);
    }
    if (v !~ /^[0-9]+[.][0-9]+[.][0-9]+$/) return 0;
    split(v, p, ".");
    for (i = 1; i <= 3; i++) if (("" p[i]) ~ /^0[0-9]/) return 0;
    return numbers(v, out);
}
function numbers(v, out, n, p, i) {
    n = split(v, p, ".");
    if (n > 3) return 0;
    out[1] = "0"; out[2] = "0"; out[3] = "0";
    for (i = 1; i <= n; i++) {
        out[i] = part(p[i]);
        if (out[i] == "") return 0;
    }
    return 1;
}
function order(a, b) {
    if (length(a) != length(b)) return length(a) < length(b) ? -1 : 1;
    if (a == b) return 0;
    return a < b ? -1 : 1;
}
function identifier(a, b, na, nb) {
    a = "" a; b = "" b;
    na = a ~ /^[0-9]+$/; nb = b ~ /^[0-9]+$/;
    if (na && nb) return order(a, b);
    if (na != nb) return na ? -1 : 1;
    if (a == b) return 0;
    return a < b ? -1 : 1;
}
function core(x, y, i, c) {
    for (i = 1; i <= 3; i++) {
        c = order(x[i], y[i]);
        if (c != 0) return c;
    }
    return 0;
}
function compare(x, y, i, c) {
    c = core(x, y);
    if (c != 0) return c;
    if (!x["pre"] || !y["pre"]) return (x["pre"] ? 0 : 1) - (y["pre"] ? 0 : 1);
    for (i = 1; i <= x["pre"] && i <= y["pre"]; i++) {
        c = identifier(x["pre", i], y["pre", i]);
        if (c != 0) return c;
    }
    return x["pre"] - y["pre"];
}
# Comparator i of the range: its operator into op, and its version into bound.
function term(i, s) {
    s = terms[i];
    op = "=";
    if (s ~ /^[<>]=/) { op = substr(s, 1, 2); s = substr(s, 3); }
    else if (s ~ /^[<>=]/) { op = substr(s, 1, 1); s = substr(s, 2); }
    return parse(s, bound);
}
# A range with one comparator that does not read is no range, wherever that
# comparator stands, and the engine refuses a range that names a build.
function readable(s, i) {
    if (index(s, "+")) return 0;
    nterms = split(blank(s), terms, " ");
    for (i = 1; i <= nterms; i++) if (!term(i)) return 0;
    return nterms > 0;
}
# Whether the range admits the version, which is left in target.
function admits(v, i, c, named) {
    if (!parse(v, target)) return 0;
    for (i = 1; i <= nterms; i++) {
        term(i);
        c = compare(target, bound);
        if (bound["pre"] && core(target, bound) == 0) named = 1;
        if (!((c == 0 && op ~ /=/) || (c > 0 && op ~ />/) || (c < 0 && op ~ /</))) return 0;
    }
    return !target["pre"] || named;
}
# What follows the colon of a key, as one scalar on its line, into text.
# 042 and 047 are the two quotes. A text with an escape is no label and no
# range, because neither holds a backslash.
function scalar(s, q, i) {
    if (s !~ /^ /) return 0;
    sub(/^[ \t]+/, "", s);
    q = substr(s, 1, 1);
    if (q == "\042" || q == "\047") {
        s = substr(s, 2);
        i = index(s, q);
        if (!i) return 0;
        text = substr(s, 1, i - 1);
        s = substr(s, i + 1);
        if (s !~ /^[ \t]*$/ && s !~ /^[ \t]+#/) return 0;
        return 1;
    }
    sub(/[ \t]+#.*$/, "", s);
    sub(/[ \t]+$/, "", s);
    text = s;
    return s !~ /^>/ && s !~ /^(~|null|Null|NULL)$/;
}
# The pin as text. A value that could need an escape in JSON is not printed.
function shown(key, ok) {
    ok = reads[key] && length(value[key]) <= 200 && value[key] ~ /^[-0-9A-Za-z.<>= ]+$/;
    return ok ? key " " value[key] : "the value of " key " in .headwater/taxonomy.yml";
}
BEGIN {
    nblanks = split("\011,\012,\013,\014,\015,\302\205,\302\240,\341\232\200,\342\200\200,\342\200\201,\342\200\202,\342\200\203,\342\200\204,\342\200\205,\342\200\206,\342\200\207,\342\200\210,\342\200\211,\342\200\212,\342\200\250,\342\200\251,\342\200\257,\342\201\237,\343\200\200", blanks, ",");
    R = "engine"; L = "engine_label";
    file = ENVIRON["HW_FILE"];
    while ((getline line < file) > 0) {
        if (!started && substr(line, 1, 3) == "\357\273\277") line = substr(line, 4);
        started = 1;
        sub(/\r$/, "", line);
        if (line ~ /^[ \t]*$/ || line ~ /^[ \t]*#/) continue;
# A line that is indented continues the value above it.
        if (line ~ /^[ \t]/) { if (key != "") reads[key] = 0; continue; }
        key = "";
        if (!match(line, /^["\047]?engine(_label)?["\047]?[ \t]*:/)) continue;
        head = substr(line, 1, RLENGTH);
        key = head ~ /label/ ? L : R;
        text = "";
        ok = !(key in reads) && (head == key ":") && scalar(substr(line, RLENGTH + 1));
        value[key] = text;
        reads[key] = ok;
    }
    if (L in reads && (value[L] !~ /^[-0-9A-Za-z.]+$/ || length(value[L]) > 64)) reads[L] = 0;
    if (R in reads && !readable(value[R])) reads[R] = 0;
    if (ENVIRON["HW_ASK"] == "build") {
        if (L in reads) {
# A label with two dots together is the text of a path that leaves a folder.
            n = reads[L] && value[L] !~ /[.][.]/ ? split(ENVIRON["HW_LABELS"], names, " ") : 0;
            for (i = 1; i <= n; i++) if (("" names[i]) == ("" value[L])) print "labels/" names[i];
            exit;
        }
        n = reads[R] ? split(ENVIRON["HW_VERSIONS"], names, " ") : 0;
        best = "";
        for (i = 1; i <= n; i++) {
            if (!admits(names[i]) || (best != "" && compare(target, top) <= 0)) continue;
            best = names[i];
            parse(best, top);
        }
        if (best != "") print "versions/" best;
        exit;
    }
    if (!(R in reads) && !(L in reads)) exit;
    if (R in reads) said = shown(R);
    if (L in reads) said = said (said == "" ? "" : " and ") shown(L);
# Each key that reads is compared, whatever the other key is. A key is asked
# for with "in" first, because reads[R] alone would add it.
    word = "y";
    if (R in reads && reads[R] && !admits(ENVIRON["HW_VERSION"])) word = "n";
    else if ((R in reads && !reads[R]) || (L in reads && !reads[L])) word = "x";
    asks = word != "n" && L in reads && reads[L];
# The folder gives no build for such a label, so the line does not name it.
    if (L in reads && (!reads[L] || value[L] ~ /^[.]|[.][.]/)) word = word "-";
    if (asks) word = word "=" value[L];
    print word " " said;
}
"#;

/// How a command of the plugin finds the engine, as `hw_e`, where
/// `lib.local.sh` defines no `hw_engine`: the build that the declaration under
/// `hw_root` pins, and else the `headwater` on the `PATH`. `hw_b` is that build,
/// or nothing where the `PATH` decides.
///
/// It takes `set -f` back, which `lib.local.sh` can have set and which stops
/// the list. With no folder of builds it starts no program. An `awk` that is
/// absent selects nothing. A shell leaves a name that opens with a dot out of
/// the list.
pub const SELECT: &str = concat!(
    r#"hw_e=$( { set +f; LC_ALL=C; hw_f=$HOME/.local/share/headwater/engines; "#,
    r#"hw_d=$hw_root/.headwater/taxonomy.yml; case $HOME in /*|[A-Za-z]:*) ;; *) exit;; esac; "#,
    r#"[ -d "$hw_f" ] || exit; "#,
    r#"hw_list() { cd "$hw_f/$1" && for hw_x in *; do case $hw_x in *[!-0-9A-Za-z.+]*) continue;; esac; "#,
    r#"[ -f "$hw_x/headwater" ] && [ -x "$hw_x/headwater" ] && printf '%s\n' "$hw_x"; done; }; "#,
    r#"hw_x=$(HW_ASK=build HW_FILE="$hw_d" HW_LABELS=$(hw_list labels) HW_VERSIONS=$(hw_list versions) "#,
    r#"LC_ALL=C awk "$(tr -d '\015' 2>/dev/null <"$hw_hooks/engine.awk")" </dev/null); "#,
    r#"[ -z "$hw_x" ] || printf '%s' "$hw_f/$hw_x/headwater" >&3; } 3>&1 >/dev/null 2>&1 ); "#,
    r#"hw_b=$hw_e; [ -n "$hw_e" ] || hw_e=$(command -v headwater 2>/dev/null) || hw_e=; "#,
);

/// What `PROGRAM` says of the pin and of the version in `VERSION`, as `hw_n`.
const PIN: &str = concat!(
    r#"hw_n=$(HW_ASK=pin HW_FILE="$hw_root/.headwater/taxonomy.yml" HW_VERSION=VERSION "#,
    r#"LC_ALL=C awk "$(tr -d '\015' 2>/dev/null <"$hw_hooks/engine.awk")" </dev/null 2>/dev/null) || hw_n=; "#,
);

/// What puts the pin into the line for no engine, which is in `hw_l`. With no
/// pin, and with no `awk`, the line stays as it is.
pub fn named_in_the_line() -> String {
    format!(
        r#"{}[ -z "$hw_n" ] || hw_l="Headwater: this repository asks for ${{hw_n#* }}, and ${{hw_l#Headwater: }}"; "#,
        PIN.replace("VERSION=VERSION", "VERSION=")
    )
}

/// What the entry of the plugin on `SessionStart` does with the engine that it
/// found, with the version in `hw_v`, before it compares versions. An engine
/// that meets the pin ends the entry. For one that does not, `print` prints
/// one line. A pin that is absent changes nothing, and neither does one with a
/// key that does not read where the other key holds.
///
/// `hw_n` opens with the word of [`PROGRAM`]. A label that is not the one of the
/// engine makes its letter `n`, and a label that is leaves the letter as it is.
///
/// The advice says where to put the right engine, and it does not ask whether
/// `HOME` lets the plugin read the folder. A build of the folder comes before
/// the `PATH`, so for one that runs, which is `hw_b`, the advice is the place of
/// that build alone. Its name has no character that a JSON string cannot hold,
/// because `hw_list` lists no other name.
///
/// The source is the last text of the line, as in the line for no engine.
pub fn compared(print: &str) -> String {
    concat!(
        r#"<pin>hw_h=; case $hw_n in ?=*|?-=*) hw_h=$("$hw_e" --build-label 2>/dev/null </dev/null) || hw_h=; "#,
        r#"hw_x=${hw_n%% *}; if [ "$hw_h" = "${hw_x#*=}" ]; then hw_n=${hw_n%%=*}; else hw_n="n${hw_n#?}"; "#,
        r#"case $hw_h in '') hw_h=' with no build label';; *[!-0-9A-Za-z.]*) hw_h=' with an unknown build label';; "#,
        r#"*) hw_h=" with the build label $hw_h";; esac; fi;; esac; "#,
        r#"case $hw_n in y*) exit 0;; n*) "#,
        r#"case $hw_v in ''|*[!-0-9A-Za-z.+]*) hw_v='of an unknown version';; esac; "#,
        r#"hw_u="Headwater: this repository asks for ${hw_n#* }, and the headwater that the hooks of this plugin run is $hw_v$hw_h."; "#,
        r#"if command -v hw_engine >/dev/null 2>&1; then hw_u="$hw_u Correct hw_engine in lib.local.sh beside these hooks."; "#,
        r#"else hw_f='in ~/.local/share/headwater/engines'; hw_x="on the PATH or $hw_f"; case $hw_b:$hw_n in "#,
        r#"?*:*) hw_b=${hw_b%/*}; hw_x="$hw_f/${hw_b##*/engines/}, in place of the build there";; "#,
        r#":n-*) hw_x='on the PATH';; esac; hw_u="$hw_u Install that engine $hw_x."; fi; "#,
        r#"<read>hw_k='<key>'; case $hw_g in v) hw_l="$hw_u $hw_k: $hw_v";; "#,
        r#"x) hw_l="$hw_u $hw_k, and this hook cannot print that value. Read it there.";; "#,
        r#"*) hw_l="$hw_u The public releases are at https://github.com/headwater-ai/headwater#readme";; esac; "#,
        r#"<print>exit 0;; esac; "#,
    )
    .replace("<pin>", &PIN.replace("=VERSION", "=\"$hw_v\""))
    .replace("<read>", READ_SOURCE)
    .replace("<key>", SOURCE_KEY_TEXT)
    .replace("<print>", print)
}

/// The argument of `sh -c` that starts the MCP server of the plugin.
///
/// The server serves the directory that it starts in, and both harnesses start
/// it in the project. So that directory is the project here, and not
/// `CLAUDE_PROJECT_DIR`, which the Copilot CLI does not set.
///
/// `lib.local.sh` loads in a subshell with its input and its output away from
/// the protocol. The subshell ends with 64 where the file loaded.
pub fn server_line() -> String {
    format!(
        "{}{}{}",
        concat!(
            r#"hw_hooks="$CLAUDE_PLUGIN_ROOT/hooks"; hw_root=$PWD; if [ -f .headwater/taxonomy.yml ]; then "#,
            r#"hw_e=$( { if [ -n "$CLAUDE_PLUGIN_ROOT" ] && [ -r "$hw_hooks/lib.local.sh" ]; then "#,
            r#". "$hw_hooks/lib.local.sh"; fi; set +e; "#,
            r#"if command -v hw_engine; then hw_e=$(hw_engine) || hw_e=; else "#,
        ),
        SELECT,
        concat!(
            r#"fi; } </dev/null >/dev/null 2>&1; printf '%s' "$hw_e"; exit 64 ); "#,
            r#"if [ $? != 64 ]; then echo 'Headwater: lib.local.sh in the hooks folder of the plugin did not load, "#,
            r#"so the MCP server did not start. Correct that file or remove it.' >&2; exit 1; fi; "#,
            r#"else hw_e=$(command -v headwater 2>/dev/null); fi; "#,
            r#"if [ -z "$hw_e" ]; then echo 'Headwater: no headwater engine was found, so the MCP server did not start. "#,
            r#"Install headwater on the PATH (https://github.com/headwater-ai/headwater#readme).' >&2; exit 1; fi; "#,
            r#"exec "$hw_e" mcp"#,
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The line is an argument of a program that two harnesses start.
    #[test]
    fn the_text_of_the_server_holds_nothing_that_a_harness_or_a_shell_rewrites() {
        let line = server_line();
        for never in ["${", "\\\\", "\n"] {
            assert!(!line.contains(never), "{never:?}");
        }
    }
}
