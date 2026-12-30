#!/bin/sh
# What the moments of `headwater hook` share. The binary carries this text and
# the text of each moment, and it runs the two together, so none of these files
# is in the repository that a hook answers for.
#
# It holds no rule of any kind: where the binary
# is, how to read one field of the JSON object the harness puts on standard
# input, and the reads of `headwater route`, `explain` and `derived` that more
# than one hook makes.
#
# Every function here fails open. No hook denies an edit or blocks a turn
# because it cannot find the binary or cannot read its input: the harness goes
# on, and the commit and the pull request still hold whatever the hook did not
# see. "Cannot find the binary" means that `hw_engine` fails, so a `hw_engine`
# that `lib.local.sh` defines counts too.
#
# Two hooks say in one line that the binary is missing (#2456). Without it,
# the write hook does not refuse a new document and the review hook does not
# check the turn, and nobody would otherwise know that these did not happen.
# The write hook tells the model, and the review hook tells the person, for
# the reason its header gives. The intent, read and touch hooks stay silent,
# because they run on every prompt or every read. The entry on `SessionStart`
# says the same one time at the start of a session (#2613). That entry calls
# no moment, so no text of this file runs for it.
#
# No interpreter is needed. The hooks call `sh`, `git`, `awk`, `sed`, `cat`
# and the `headwater` binary, and the binary is what reads JSON.
#
# A repository can extend the hooks. When `.claude/hooks/lib.local.sh` is
# there, it is read last. A repository that selects `copilot-cli` keeps the
# file in `.github/hooks/`, and that one is read in its place (#2692). It can define `hw_engine` to find a binary that is
# not on the `PATH`, which the hook entry also calls, `hw_no_engine_line` to
# replace the line below, `hw_local_intent` to run after each route, and
# `hw_local_review` to replace the review at the end of a turn.

# The directory that can hold `lib.local.sh`. The binary sets `$0` to a path
# in `.claude/hooks/`, or in `.github/hooks/` when the entry of a hook file of
# the Copilot CLI called it. A script that reads this file by its path is in
# the first.
case $0 in
    */*) hw_hooks=${0%/*} ;;
    *) hw_hooks=. ;;
esac

# The repository these hooks answer for. The harness sets
# `CLAUDE_PROJECT_DIR`, and a test sets `HEADWATER_HOOK_ROOT` to point a hook
# at another corpus.
hw_root=${HEADWATER_HOOK_ROOT:-${CLAUDE_PROJECT_DIR:-$PWD}}

# How many entries of one `governs` pattern the edit-time advisory lists
# before it prints the pattern and its count alone.
hw_governs_listed_at_most=20

# The `headwater` binary, or nothing and a non-zero status when there is none.
#
# A hook that has already found its binary can pin it in `hw_engine_pin`, and
# every read below then uses that binary.
hw_engine() {
    if [ -n "${hw_engine_pin:-}" ] && [ -x "$hw_engine_pin" ]; then
        printf '%s' "$hw_engine_pin"
        return 0
    fi
    engine=$(command -v headwater 2>/dev/null) && [ -n "$engine" ] || {
        engine=
        return 1
    }
    printf '%s' "$engine"
}

# The line that the write hook and the review hook print when `hw_engine`
# fails. `$1` says what did not happen. With no binary there is no `hw_quote`,
# so each hook pastes this line into a JSON string as it is: the line, and the
# text that each caller passes, must hold no `"`, no `\` and no control
# character. `printf` is built into `sh`, so this needs no `PATH`.
#
# The declaration can state where the engine of the repository comes from, in
# one line `engine_source` (#2613). The first long line below reads that
# line and the second makes the sentence. Each hook entry holds the same two
# lines, and a test of the engine compares them with these, so the entry and
# the verb print one sentence for one declaration. Change neither here. The
# body is a subshell, because the reader sets `LC_ALL`.
hw_no_engine_line() (
    hw_w=$1
    LC_ALL=C; hw_g=; hw_v=; hw_d="$hw_root/.headwater/taxonomy.yml"; if [ -f "$hw_d" ] && [ -r "$hw_d" ]; then hw_b=$(printf '\357\273\277'); hw_r=$(printf '\r'); hw_t=$(printf '\t'); while IFS= read -r hw_x || [ -n "$hw_x" ]; do hw_x=${hw_x#"$hw_b"}; hw_b=; hw_x=${hw_x%"$hw_r"}; if [ -z "$hw_g" ]; then case $hw_x in engine_source:*) hw_v=${hw_x#engine_source:}; hw_g=x; case $hw_v in ' '*) hw_v=${hw_v#"${hw_v%%[! ]*}"}; case $hw_v in ''|'#'*) ;; \"*) hw_v=${hw_v#\"}; case $hw_v in *\"*) hw_a=${hw_v#*\"}; hw_v=${hw_v%%\"*}; hw_g=q;; esac;; \'*) hw_v=${hw_v#\'}; case $hw_v in *\'*) hw_a=${hw_v#*\'}; hw_v=${hw_v%%\'*}; hw_g=q;; esac;; [A-Za-z0-9/._~\(]*) hw_v=${hw_v%%' #'*}; hw_v=${hw_v%"${hw_v##*[! ]}"}; case $hw_v in *': '*|*:|'~'|null|Null|NULL) ;; *) hw_g=c;; esac;; esac;; esac; if [ "$hw_g" = q ]; then hw_a=${hw_a%%' #'*}; hw_g=x; case $hw_a in *[!\ ]*) ;; *) hw_g=c;; esac; fi; if [ "$hw_g" = c ]; then case $hw_v in ''|*[!-A-Za-z0-9_./:@+~#,\(\)=?%\&\ ]*) hw_g=x;; *[!\ ]*) [ "${#hw_v}" -le 200 ] || hw_g=x;; *) hw_g=x;; esac; fi; [ "$hw_g" = c ] || break;; esac; else case $hw_x in ''|'#'*) continue;; [!\ "$hw_t"]*) break;; esac; hw_y=${hw_x#"${hw_x%%[! $hw_t]*}"}; case $hw_y in ''|'#'*) ;; *) hw_g=x; break;; esac; fi; done < "$hw_d"; [ "$hw_g" != c ] || hw_g=v; fi;
    hw_i='Install headwater on the PATH'; hw_j='or define hw_engine in lib.local.sh beside these hooks.'; hw_k='The line engine_source of .headwater/taxonomy.yml in this repository states where its engine comes from'; case $hw_g in v) hw_l="Headwater: no headwater engine was found, so $hw_w. $hw_i, $hw_j $hw_k: $hw_v";; x) hw_l="Headwater: no headwater engine was found, so $hw_w. $hw_i, $hw_j $hw_k, and this hook cannot print that value. Read it there.";; *) hw_l="Headwater: no headwater engine was found, so $hw_w. $hw_i (https://github.com/headwater-ai/headwater#readme), $hw_j";; esac;
    printf '%s' "$hw_l"
)

# One top-level or one nested field of the JSON object on standard input, as a
# bare string. `hw_field "$input" tool_input file_path` reads `.tool_input
# .file_path`. It prints nothing when the field is absent or the input will
# not parse, and the caller reads that as "the harness said nothing".
hw_field() {
    _json=$1
    shift
    _engine=$(hw_engine) || return 1
    printf '%s' "$_json" | "$_engine" json field "$@" 2>/dev/null
}

# The repository, read from the `cwd` member of the payload.
#
# `CLAUDE_PROJECT_DIR` names the checkout a session started in and never
# moves, and `cwd` follows the session into a worktree or a subdirectory. So
# the top of the work tree that holds `cwd` is the repository, where that tree
# holds a taxonomy lock. Read every payload field that is not about the
# checkout before this call.
#
# `HEADWATER_HOOK_ROOT` always wins. Any failure returns `hw_root` unchanged.
hw_resolve_root() {
    if [ -n "${HEADWATER_HOOK_ROOT:-}" ]; then
        printf '%s' "$hw_root"
        return 0
    fi
    _cwd=$(hw_field "$1" cwd) && [ -n "$_cwd" ] || {
        printf '%s' "$hw_root"
        return 0
    }
    _top=$(git -C "$_cwd" rev-parse --show-toplevel 2>/dev/null) && [ -n "$_top" ] && [ -f "$_top/.headwater/taxonomy.lock" ] || {
        printf '%s' "$hw_root"
        return 0
    }
    printf '%s' "$_top"
}

# A path that opens with a drive, such as `C:\a\b`, with `/` between its
# parts. On Windows, Claude Code names a file `C:\a\b` and git names its work
# tree `C:/a`, so without this a hook never finds the file under the
# repository (#1601). Any other path prints as it came, so a POSIX name that
# holds a backslash keeps it.
hw_slash() {
    case $1 in
        [A-Za-z]:[\\/]*) printf '%s' "$1" | tr '\\' '/' ;;
        *) printf '%s' "$1" ;;
    esac
}

# How many elements the array or the object at that path holds. An empty
# array and an absent member are different facts, and `hw_field` gives the
# same nothing for both.
hw_count() {
    _json=$1
    shift
    _engine=$(hw_engine) || return 1
    printf '%s' "$_json" | "$_engine" json count "$@" 2>/dev/null
}

# A JSON string literal, so a hook can put a path or a report into the object
# it writes back without breaking it.
hw_quote() {
    _engine=$(hw_engine) || return 1
    printf '%s' "$1" | "$_engine" json quote 2>/dev/null
}

# The git common dir of `hw_root`, absolute. Every worktree of one clone
# answers the same path, so state that a session leaves for a later hook goes
# there. Empty, with a non-zero status, on any failure.
hw_common_dir() {
    _common=$(git -C "$hw_root" rev-parse --git-common-dir 2>/dev/null) || return 1
    [ -n "$_common" ] || return 1
    # Git for Windows names an absolute directory `C:/a`, and a join onto the
    # root would name `C:/r/C:/a`, which no hook can make (#1601).
    case $_common in
        /* | [A-Za-z]:[\\/]*) ;;
        *) _common="$hw_root/$_common" ;;
    esac
    printf '%s' "$_common"
}

# The first path an `apply_patch` call names. Codex passes the patch text
# under `tool_input.command` and no `file_path`. The Copilot CLI passes the
# text as `tool_input` itself, for a model that edits with a patch (#2576). The
# header lines of the patch name the files: `*** Add File: <path>`, `*** Update File: <path>` and
# `*** Delete File: <path>`. Only the first path reaches the hooks, and the
# commit holds the rest.
hw_patch_path() {
    _patch=$(hw_field "$1" tool_input command) \
        || _patch=$(hw_field "$1" tool_input) \
        || return 1
    _first=$(printf '%s\n' "$_patch" |
        sed -n -e 's/^\*\*\* Add File: *//p' \
            -e 's/^\*\*\* Update File: *//p' \
            -e 's/^\*\*\* Delete File: *//p' |
        sed -n -e '1s/[[:space:]]*$//p')
    [ -n "$_first" ] || return 1
    printf '%s' "$_first"
}

# The mark of a document that is not live, or nothing and a non-zero status
# for a live one. `$1` is the JSON, and the words after it are the path to the
# object that holds `state`, `live` and `replaced_by`: a pointer of `route`, or
# nothing for the document of `explain`. The words are the ones that
# `Lifecycle::said` of the engine writes, and a test compares the two (#2775).
hw_lifecycle_mark() {
    _json=$1
    shift
    [ "$(hw_field "$_json" "$@" live)" = false ] || return 1
    _state=$(hw_field "$_json" "$@" state) || _state=
    _ends=$(hw_count "$_json" "$@" replaced_by) || _ends=0
    _named= _end=0
    while [ "$_end" -lt "$_ends" ]; do
        _by_id=$(hw_field "$_json" "$@" replaced_by "$_end" id) || _by_id=
        _by_path=$(hw_field "$_json" "$@" replaced_by "$_end" path) || _by_path=
        _by_live=
        [ "$(hw_field "$_json" "$@" replaced_by "$_end" live)" = false ] && _by_live=', not in force'
        _named="$_named${_named:+; }${_by_id:+$_by_id, }$_by_path$_by_live"
        _end=$((_end + 1))
    done
    if [ -n "$_named" ]; then
        printf '[%sreplaced by %s]' "${_state:+$_state: }" "$_named"
    else
        printf '[%snot live, and no replacement in force is named]' "${_state:+$_state: }"
    fi
}

# The pointers of one `headwater route --json` document whose evidence is
# `by` (`anchor` or `terms`), one line each, as `path (name) — summary [mark]`,
# or nothing and a non-zero status when none is. A part that the document does
# not have is left out, and `hw_lifecycle_mark` gives the mark. Every value is
# a member of the JSON, so no line of rendered text is picked apart.
hw_route_pointers() {
    _json=$1 _by=$2
    _total=$(hw_count "$_json" pointers) || return 1
    _lines= _at=0
    while [ "$_at" -lt "$_total" ]; do
        _evidence=$(hw_field "$_json" pointers "$_at" evidence by) || _evidence=
        if [ "$_evidence" = "$_by" ]; then
            _path=$(hw_field "$_json" pointers "$_at" path) || _path=
            _name=$(hw_field "$_json" pointers "$_at" name) || _name=
            _summary=$(hw_field "$_json" pointers "$_at" summary) || _summary=
            _mark=$(hw_lifecycle_mark "$_json" pointers "$_at") || _mark=
            _lines="$_lines
  $_path${_name:+ ($_name)}${_summary:+ — $_summary}${_mark:+ $_mark}"
        fi
        _at=$((_at + 1))
    done
    [ -n "$_lines" ] || return 1
    printf '%s\n' "${_lines#?}"
}

# The pointer lines of every document that declares it governs one path, or
# nothing and a non-zero status when none does. The read hook and the write
# hook both ask this one function.
#
# Each helper that asks `route` about a path gives the path with `--path`,
# which reads it whole (#2649). As a task, a path with a space is two words,
# and the punctuation comes off both ends of each one.
# `--path=<path>` is one word, so a path that opens with `-` is the value.
hw_governing_pointers() {
    _engine=$(hw_engine) || return 1
    _route=$("$_engine" route --json --root "$hw_root" --path="$1" 2>/dev/null) || return 1
    hw_route_pointers "$_route" anchor
}

# Whether one path is a source of the lock: the consumer declaration, or a
# `path` that `.headwater/taxonomy.lock` lists under `sources:`. An edit to
# one changes no declaration a check reads until `headwater taxonomy resolve`
# runs (#1975). The lock is the one file a hook reads that no verb prints, and
# it reads only the list, so it decides nothing the engine does not.
hw_lock_source() {
    [ "$1" = ".headwater/taxonomy.yml" ] && return 0
    _lock="$hw_root/.headwater/taxonomy.lock"
    [ -f "$_lock" ] || return 1
    sed -n '/^  sources:$/,/^[^ ]/s/^    - path: *//p' "$_lock" | grep -Fqx -- "$1"
}

# One line naming every governing edge of one path that went suspect, or
# nothing and a non-zero status when none did. An edge is suspect when it
# records a `verified_revision` and its target has another revision now. The
# binary decides that, with the comparison `headwater check` makes.
hw_suspect_edges() {
    _engine=$(hw_engine) || return 1
    _route=$("$_engine" route --json --root "$hw_root" --path="$1" 2>/dev/null) || return 1
    _total=$(hw_count "$_route" pointers) || return 1
    _edges= _n=0 _at=0
    while [ "$_at" -lt "$_total" ]; do
        _count=$(hw_count "$_route" pointers "$_at" evidence suspect) || _count=0
        _path=$(hw_field "$_route" pointers "$_at" path) || _path=
        _e=0
        while [ "$_e" -lt "$_count" ]; do
            _target=$(hw_field "$_route" pointers "$_at" evidence suspect "$_e" target) || _target=
            _verified=$(hw_field "$_route" pointers "$_at" evidence suspect "$_e" verified) || _verified=
            _current=$(hw_field "$_route" pointers "$_at" evidence suspect "$_e" current) || _current=
            _edges="$_edges, the edge of $_path onto $_target (verified at $_verified, now at $_current)"
            _n=$((_n + 1))
            _e=$((_e + 1))
        done
        _at=$((_at + 1))
    done
    [ "$_n" -gt 0 ] || return 1
    case $_n in 1) _noun='edge' _it='it' ;; *) _noun='edges' _it='each one' ;; esac
    printf 'Headwater: this edit left %s governing %s suspect: %s. `headwater check` reports %s under relation.target.suspect.\n' \
        "$_n" "$_noun" "${_edges#, }" "$_it"
}

# The account of one path that the governed scope admits and that no document
# governs, or nothing and a non-zero status for any other path. It is the
# block `headwater route` writes under the line naming the path, and the
# pointers the same route reached by terms, where there are any. The binary
# writes every line, so the hook holds no scope pattern and no relation name.
hw_ungoverned_in_scope() {
    _engine=$(hw_engine) || return 1
    _route=$("$_engine" route --json --root "$hw_root" --path="$1" 2>/dev/null) || return 1
    _text=$(hw_field "$_route" text) || return 1
    # The route was asked about one path, so the one head line is the block,
    # whatever path it names: an edit through a symlink is named by the file
    # the link reaches.
    _block=$(printf '%s\n' "$_text" | awk '
        /^  [^ ].* is in the governed scope, and nothing governs it$/ { on = 1; print; next }
        on && /^    / { print; next }
        { on = 0 }')
    [ -n "$_block" ] || return 1
    printf '%s\n' "$_block"
    _reached=$(hw_route_pointers "$_route" terms) || return 0
    printf '\nThe route reached these documents by the terms of the path, and none of them declares the edge:\n%s\n' "$_reached"
}

# What one document governs, and which documents declare an edge onto it, as
# two lists, each under a heading that carries its count. Nothing, and a
# non-zero status, when both are empty or the path is not a document.
#
# Every fact comes from `headwater explain --json`. An outbound entry counts
# where its relation is `governs`, and every inbound entry counts. A pattern
# is named by the entries it matched, which the binary writes as
# `reach.members[i].paths`, so the hook matches no glob itself. A pattern
# past `hw_governs_listed_at_most` entries prints its count and no entry. The
# heading count is the number of distinct entries, which the binary writes as
# `governed_entries`.
hw_governed_by_document() {
    _engine=$(hw_engine) || return 1
    _explain=$("$_engine" explain --json --paths-at-most "$hw_governs_listed_at_most" --root "$hw_root" "$1" 2>/dev/null) || return 1
    _total=$(hw_count "$_explain" related) || return 1
    _governs= _governs_n=0 _summed=0 _cites= _cites_n=0 _at=0
    while [ "$_at" -lt "$_total" ]; do
        _relation=$(hw_field "$_explain" related "$_at" relation) || _relation=
        _inbound=$(hw_field "$_explain" related "$_at" inbound) || _inbound=
        _members=0
        if [ "$_inbound:$_relation" = false:governs ]; then
            _members=$(hw_count "$_explain" related "$_at" reach members) || _members=0
        fi
        if [ "$_members" -gt 0 ]; then
            _m=0
            while [ "$_m" -lt "$_members" ]; do
                _pattern=$(hw_field "$_explain" related "$_at" reach members "$_m" pattern) || _pattern=
                _matched=$(hw_field "$_explain" related "$_at" reach members "$_m" matched) || _matched=0
                _m=$((_m + 1))
                [ -n "$_pattern" ] || continue
                _first=
                if [ "$_matched" -eq 1 ]; then
                    _first=$(hw_field "$_explain" related "$_at" reach members "$((_m - 1))" paths 0) || _first=
                fi
                _files=files
                [ "$_matched" -eq 1 ] && _files=file
                if [ "$_matched" -eq 1 ] && [ "$_first" = "$_pattern" ]; then
                    _governs="$_governs
  $_pattern"
                elif [ "$_matched" -le "$hw_governs_listed_at_most" ]; then
                    _governs="$_governs
  $_pattern ($_matched $_files):"
                    _p=0
                    while [ "$_p" -lt "$_matched" ]; do
                        _path=$(hw_field "$_explain" related "$_at" reach members "$((_m - 1))" paths "$_p") || _path=
                        _p=$((_p + 1))
                        [ -n "$_path" ] || continue
                        _governs="$_governs
    $_path"
                    done
                else
                    _governs="$_governs
  $_pattern ($_matched $_files, not listed past $hw_governs_listed_at_most)"
                fi
                _summed=$((_summed + _matched))
            done
            _at=$((_at + 1))
            continue
        fi
        # `targets` holds one member per target as written, and a member may
        # hold a comma itself.
        _count=$(hw_count "$_explain" related "$_at" targets) || _count=0
        _t=0
        while [ "$_t" -lt "$_count" ]; do
            _target=$(hw_field "$_explain" related "$_at" targets "$_t") || _target=
            _t=$((_t + 1))
            [ -n "$_target" ] || continue
            case $_inbound:$_relation in
                false:governs)
                    _governs="$_governs
  $_target"
                    _governs_n=$((_governs_n + 1)) ;;
                true:*)
                    _cites="$_cites
  $_target ($_relation)"
                    _cites_n=$((_cites_n + 1)) ;;
            esac
        done
        _at=$((_at + 1))
    done
    # Two edges can reach one entry, so the count is the union the binary
    # writes, and the sum stands in only where a binary writes no union.
    if [ "$_summed" -gt 0 ]; then
        _union=$(hw_field "$_explain" governed_entries) || _union=$_summed
        _governs_n=$((_governs_n + _union))
    fi
    [ "$_governs_n" -gt 0 ] || [ "$_cites_n" -gt 0 ] || return 1
    if [ "$_governs_n" -gt 0 ]; then
        printf 'It governs these code paths (%s):%s\n' "$_governs_n" "$_governs"
        [ "$_cites_n" -gt 0 ] && printf '\n'
    fi
    if [ "$_cites_n" -gt 0 ]; then
        printf 'These documents declare an edge onto it (%s):%s\n' "$_cites_n" "$_cites"
    fi
    return 0
}

# The account of one path that a producer writes, or nothing and a non-zero
# status when the path is not one. It prints two lines. The first is the
# heading `headwater derived` writes over the path: the row, the treatment and
# the reason. The second is the command that rebuilds the path, and it is
# empty where no producer rebuilds it.
#
# `headwater derived` takes no path and has no `--json`, so this reads the
# section under the line `N paths hold a record whose shape decides its
# merge` and matches a path line exactly. The exit status of the verb is
# ignored, because the report is valid when it exits 1.
hw_derived_report() {
    _engine=$(hw_engine) || return 1
    _derived=$("$_engine" derived --root "$hw_root" 2>/dev/null)
    [ -n "$_derived" ] || return 1
    _found=$(printf '%s\n' "$_derived" | awk -v path="$1" '
        /^[0-9]+ paths hold a record whose shape decides its merge$/ { on = 1; next }
        !on { next }
        /^  [^ ].* — takes `/ { head = substr($0, 3); next }
        /^    / {
            line = substr($0, 5)
            if (line == path) { print head; print ""; exit }
            prefix = path " — rerun with `"
            if (index(line, prefix) == 1 && substr(line, length(line)) == "`") {
                cmd = substr(line, length(prefix) + 1)
                print head
                print substr(cmd, 1, length(cmd) - 1)
                exit
            }
            next
        }
        /^[^ ]/ { head = "" }')
    [ -n "$_found" ] || return 1
    printf '%s\n' "$_found"
}

# Whether `hw_root` is stopped part way through a merge, a rebase, a
# cherry-pick or a revert. It prints the name of the operation, or nothing and
# a non-zero status. Git keeps that state for each worktree, so this reads the
# git dir of this worktree and not the common dir.
hw_merge_state() {
    _gitdir=$(git -C "$hw_root" rev-parse --git-dir 2>/dev/null) || return 1
    [ -n "$_gitdir" ] || return 1
    case $_gitdir in
        /* | [A-Za-z]:[\\/]*) ;;
        *) _gitdir="$hw_root/$_gitdir" ;;
    esac
    if [ -e "$_gitdir/MERGE_HEAD" ]; then printf 'merge'
    elif [ -e "$_gitdir/rebase-merge" ] || [ -e "$_gitdir/rebase-apply" ]; then printf 'rebase'
    elif [ -e "$_gitdir/CHERRY_PICK_HEAD" ]; then printf 'cherry-pick'
    elif [ -e "$_gitdir/REVERT_HEAD" ]; then printf 'revert'
    else return 1
    fi
}

# The paths git reports as unmerged in `hw_root`, one per line.
hw_unmerged_paths() {
    git -C "$hw_root" diff --name-only --diff-filter=U 2>/dev/null
}

# The file of the paths one session wrote, under the git common dir. The
# touch hook appends to it, and the review hook reads it.
hw_touched_file() {
    _common=$(hw_common_dir) || return 1
    printf '%s' "$_common/headwater-session/$1/touched"
}

# The file of the base revision of one session in the work tree of `hw_root`,
# beside the record of the touched paths. The intent, read and touch hooks
# write it, and the review hook reads it. Each linked work tree has a file of its own, with the
# name that git gave the work tree, because each one has a `HEAD` of its own:
# a session that starts in one work tree and moves to another would otherwise
# read each commit between the two as its own change.
#
# It removes a record that is older than the linked work tree. A work tree
# that was removed and made again has the name of the first one, and the record
# of the first one is no base of the second. Git writes `commondir` once, when
# it makes a linked work tree, and the main work tree has no such file.
hw_base_file() {
    _common=$(hw_common_dir) || return 1
    _dir=$(git -C "$hw_root" rev-parse --git-dir 2>/dev/null) || return 1
    _tree=
    case $_dir in
        */worktrees/*) [ "${_dir##*/}" = ".git" ] || _tree=".${_dir##*/}" ;;
    esac
    _base="$_common/headwater-session/$1/base$_tree"
    if [ "$_dir/commondir" -nt "$_base" ]; then
        rm -f "$_base" 2>/dev/null
    fi
    printf '%s' "$_base"
}

# Record the commit that `HEAD` names as the base revision of the session
# `$1`, once: a file that is there stays as it is, so a later moment of the
# session does not move the base. It prints nothing and it always succeeds.
# With no session, no git directory, no commit or no directory that it can
# write, it leaves no record, and the review then reads against `HEAD`.
hw_record_base() {
    [ -n "$1" ] || return 0
    _file=$(hw_base_file "$1") || return 0
    [ -e "$_file" ] && return 0
    _head=$(git -C "$hw_root" rev-parse --verify --quiet 'HEAD^{commit}' 2>/dev/null) || return 0
    [ -n "$_head" ] || return 0
    mkdir -p "${_file%/*}" 2>/dev/null || return 0
    # `set -C` refuses a file that another moment wrote in the meantime.
    ( set -C && printf '%s\n' "$_head" > "$_file" ) 2>/dev/null
    return 0
}

# The revision that the changed set is read against. It is the first line of
# the file `$1` where that line is a full object name, in lower-case
# hexadecimal, of a commit that this repository holds. It is `HEAD` in every
# other condition: no file, an empty file, text that is no object name, and
# the name of a commit that is not here. Each of those says that nobody
# observed the start of the session, and none says that nothing changed.
hw_base_revision() {
    _base=
    if [ -n "$1" ] && [ -f "$1" ]; then
        IFS= read -r _base < "$1" 2>/dev/null || :
    fi
    case $_base in
        *[!0-9a-f]*) _base= ;;
    esac
    if [ "${#_base}" -ge 40 ] \
        && git -C "$hw_root" rev-parse --verify --quiet "$_base^{commit}" >/dev/null 2>&1; then
        printf '%s' "$_base"
    else
        printf 'HEAD'
    fi
}

# The changed set of `hw_root`, one path per line and each path once, relative
# to `hw_root`. First the lines of the file `$1`, which is the record of a
# session and can be absent. Then what git reports as changed in the work tree
# against the base revision of the session, which `hw_base_revision` reads
# from the file `$2`: committed, modified, staged and deleted paths, and then
# each new file that git does not ignore. With no usable record the base is
# `HEAD`, and a change that the session committed is not in the set (#2652).
# A rename is its old path and its new one. With no commit there is no `HEAD`,
# and each file that git does not ignore is new. Nothing, with a non-zero
# status, outside a git work tree.
hw_changed_paths() {
    _inside=$(git -C "$hw_root" rev-parse --is-inside-work-tree 2>/dev/null) || return 1
    [ "$_inside" = "true" ] || return 1
    {
        if [ -n "$1" ] && [ -s "$1" ]; then cat "$1"; fi
        if git -C "$hw_root" rev-parse --verify --quiet HEAD >/dev/null 2>&1; then
            _against=$(hw_base_revision "${2:-}")
            git -C "$hw_root" -c core.quotePath=false diff --name-only --no-renames --relative "$_against" 2>/dev/null
            git -C "$hw_root" -c core.quotePath=false ls-files --others --exclude-standard 2>/dev/null
        else
            git -C "$hw_root" -c core.quotePath=false ls-files --cached --others --exclude-standard 2>/dev/null
        fi
    } | awk 'length($0) > 0 && !seen[$0]++'
}

# How many paths of the changed set one `route` answers for, and how many
# lines the advisory of the review prints. The contract states both bounds.
hw_review_paths=100
hw_review_lines=20

# The advisory of the review: one line for each pair of a changed path and a
# document that governs it and is not in the changed set. `$1` is the record
# of the session, or nothing, and `$2` is the file of its base revision, or
# nothing. Call it in a command substitution, because it sets `IFS` and
# `set -f`.
#
# One `headwater route --json` answers for the whole set, and the hook holds no
# pattern and no relation name: a pointer whose evidence is `anchor` is a
# document that governs, and its `evidence.anchors` are the paths of the route
# that it governs.
#
# Each path goes to `route` as one `--path`, which reads it whole (#2649). So
# a space, a first character such as `_` and a last character such as `~` stay
# in the path, and the route needs no word beside the paths. The only paths
# that get no question are those past the bound. The advisory counts them and
# says how many.
#
# A line is printed only for an anchor that is one of the paths asked.
# `route` also names the file that a path reaches through a symlink (#1433),
# so an anchor can be a path that did not change, and that one gets no line.
#
# The line of a document that is not live ends in `hw_lifecycle_mark`, and the
# document is never left out. When a printed line names a document that
# something replaced, one sentence says to leave that document as it is
# (#2790). `replaced_by` decides it and no state name does, because the states
# are the adopter's. A draft with no replacement gets its mark alone, because
# it is still owed the change.
#
# It prints nothing, with a non-zero status, when there is nothing to say:
# no git work tree, an empty set, a `route` that fails, or no pair and no path
# past the bound.
hw_review_advisory() {
    _changed=$(hw_changed_paths "$1" "${2:-}") || return 1
    [ -n "$_changed" ] || return 1
    _engine=$(hw_engine) || return 1
    _ask= _asked=0 _skipped=0
    set -f
    IFS='
'
    # The positional parameters hold the call, so that each path is one
    # argument, whatever characters it holds. `--path=<path>` is one word, so
    # a path that opens with `-` is still the value.
    set -- route --json --root "$hw_root"
    for _path in $_changed; do
        if [ "$_asked" -lt "$hw_review_paths" ]; then
            _ask="$_ask
$_path"
            set -- "$@" --path="$_path"
            _asked=$((_asked + 1))
        else
            _skipped=$((_skipped + 1))
        fi
    done
    _lines= _pairs=0 _leave=
    if [ "$_asked" -gt 0 ]; then
        _route=$("$_engine" "$@" 2>/dev/null) || return 1
        _total=$(hw_count "$_route" pointers) || return 1
        _at=0
        while [ "$_at" -lt "$_total" ]; do
            _by=$(hw_field "$_route" pointers "$_at" evidence by) || _by=
            _doc=$(hw_field "$_route" pointers "$_at" path) || _doc=
            _held=1
            if [ "$_by" = "anchor" ] && [ -n "$_doc" ]; then
                case "
$_changed
" in
                    *"
$_doc
"*) ;;
                    *) _held=0 ;;
                esac
            fi
            if [ "$_held" -eq 0 ]; then
                _name= _mark= _new=0
                if [ "$_pairs" -lt "$hw_review_lines" ]; then
                    _name=$(hw_field "$_route" pointers "$_at" name) || _name=
                    if _mark=$(hw_lifecycle_mark "$_route" pointers "$_at"); then
                        _new=$(hw_count "$_route" pointers "$_at" replaced_by) || _new=0
                    fi
                fi
                _count=$(hw_count "$_route" pointers "$_at" evidence anchors) || _count=0
                _i=0
                while [ "$_i" -lt "$_count" ] && [ "$_pairs" -lt "$hw_review_lines" ]; do
                    _anchor=$(hw_field "$_route" pointers "$_at" evidence anchors "$_i") || _anchor=
                    case "$_ask
" in
                        *"
$_anchor
"*)
                            _lines="$_lines
  $_anchor — $_doc${_name:+ ($_name)}${_mark:+ $_mark}"
                            [ "$_new" -eq 0 ] || _leave=' Leave a document that is marked as replaced as it is. Review its replacement instead, unless the mark says that it is not in force.'
                            _pairs=$((_pairs + 1))
                            ;;
                    esac
                    _i=$((_i + 1))
                done
                _pairs=$((_pairs + _count - _i))
            fi
            _at=$((_at + 1))
        done
    fi
    [ "$_pairs" -gt 0 ] || [ "$_skipped" -gt 0 ] || return 1
    if [ "$_pairs" -gt 0 ]; then
        printf 'Headwater: a file changed that a document governs, and the document did not change. Read each document, and change it where the file made it false.%s\n%s\n' "$_leave" "${_lines#?}"
        if [ "$_pairs" -gt "$hw_review_lines" ]; then
            printf '  and %s more that this list does not name\n' "$((_pairs - hw_review_lines))"
        fi
    fi
    if [ "$_skipped" -gt 0 ]; then
        _plural=s
        [ "$_skipped" -eq 1 ] && _plural=
        printf 'Headwater: the review did not ask about %s changed path%s. It asks which documents govern the first %s changed paths.\n' "$_skipped" "$_plural" "$hw_review_paths"
    fi
    return 0
}

# The event that a line of `write` names where the hook has not read the
# payload. The entry on `PostToolUse` sets `HEADWATER_HOOK_EVENT` on its call of
# the verb, and Claude Code refuses an object that names another event than the
# one that ran (#2890). The value itself is never printed.
hw_write_event() {
    case ${HEADWATER_HOOK_EVENT:-} in
        PostToolUse) printf PostToolUse ;;
        *) printf PreToolUse ;;
    esac
}

# What the hook says when `lib.local.sh` ends the shell while it loads, such
# as a command that fails under `set -e` or a syntax error (#2605). The status
# of the shell is then 1 or 2, and 2 blocks. So this trap prints one line and
# exits 0. After the load it does nothing, and it stays set, because to clear
# it would clear a trap of the file. The hook entry holds the same guard, and
# a test holds the two outputs to one text.
hw_not_loaded() {
    set +eu
    if [ -z "$hw_ok" ] && [ "$hw_s" != 0 ]; then
        # A `bash` that met a syntax error under `set -e` still has standard
        # output on /dev/null here, and the first one is descriptor 6.
        (: >&6) && exec >&6
        hw_m=${0##*/} hw_m=${hw_m%.sh}
        hw_f='{"hookSpecificOutput":{"hookEventName":"PreToolUse","additionalContext":"%s"}}'
        [ "$hw_m" != write ] || hw_f='{"hookSpecificOutput":{"hookEventName":"'$(hw_write_event)'","additionalContext":"%s"}}'
        case $hw_m${COPILOT_CLI:+-copilot} in
            review) hw_f='{"systemMessage":"%s"}' ;;
            review-*) hw_f='{"type":"progress","message":"%s"}' ;;
            *-copilot) hw_f='{"additionalContext":"%s"}' ;;
            intent) hw_f=%s ;;
        esac
        printf "$hw_f\n" "Headwater: lib.local.sh beside these hooks did not load, so the $hw_m hook did not run. Correct that file or remove it."
        exit 0
    fi
}

# The extension of this repository, read last so that it can replace any
# function above. What it prints while it loads reaches nobody, as in the hook
# entry.
if [ -r "$hw_hooks/lib.local.sh" ]; then
    hw_ok=
    exec 6>&-
    trap '{ hw_s=$?; hw_not_loaded; } 2>/dev/null' EXIT
    . "$hw_hooks/lib.local.sh" 6>&1 >/dev/null 2>&1
    # An option that the file left on is not an answer of the hook. Under `-e`
    # a command that fails in a moment ends it with no output, `-C` refuses a
    # file that a moment writes again, and `-a` exports each variable until no
    # command starts. The file itself still loads under its own options.
    set +aCe
    hw_ok=1
fi
