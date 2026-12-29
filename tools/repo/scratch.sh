#!/bin/sh
# The one recursive delete of a fixture suite, with the path checked first.
#
# A suite makes its scratch with `mktemp -d` and deletes it in a trap. The
# owner allows that delete where the script checks the path before it
# (HW-OBL-0293 item 10): a variable that is empty, that a later line moved, or
# that a link leads out of the scratch must delete nothing. This file is the
# copy of that check a suite sources, so that no suite writes its own.
#
# Usage, from a suite that already knows its own root:
#
#     . "$root/tools/repo/scratch.sh"
#     scratch=$(mktemp -d) || exit 1
#     scratch_root "$scratch" || exit 1
#     trap 'scratch_rm "$scratch"' EXIT
#     ...
#     scratch_rm "$scratch/case-1"
#
# scratch_root DIR   registers the directory that `mktemp -d` just made. It
#                    refuses one that is not empty, and one that is neither
#                    directly under `${TMPDIR:-/tmp}` nor under a directory
#                    that is registered already.
# scratch_ok PATH    answers whether `scratch_rm` may delete PATH, by its exit
#                    status, and deletes nothing.
# scratch_rm PATH... deletes each PATH that is a registered directory or is
#                    under one. A path that does not exist is a quiet success,
#                    because a trap on `EXIT` and on a signal runs twice.
#
# A refusal is one line on standard error and a nonzero status. Refused: no
# path, an empty path, a relative path, `/`, a path with a `.` or `..` part, a
# link, and a path outside each registered directory. The parent of the path
# is resolved first, so a link in the middle of a path does not lead out, and
# the resolved path is the one that is deleted.
#
# Sourcing this file clears the register. A child process that sources it
# again therefore starts with nothing registered, whatever it inherited.
#
# `tools/repo/scratch-cleanup-fixtures.sh` holds this file, and it fails a
# suite of the default list of `tools/run/pre-pr.sh` that deletes another way.
# Plain `sh`, because CI runs `dash`.

_scratch_nl='
'
_scratch_roots=$_scratch_nl
_scratch_at=

# _scratch_refuse REASON PATH
_scratch_refuse() {
    printf 'scratch.sh: refused, because %s: [%s]\n' "$1" "$2" >&2
    return 1
}

# _scratch_resolve PATH: puts the path with its parent resolved in
# `_scratch_at`, or nothing there when PATH does not exist.
_scratch_resolve() {
    _scratch_at=
    _scratch_path=$1
    case $_scratch_path in
        '') _scratch_refuse 'the path is empty' "$1"; return 1 ;;
        /*) ;;
        *) _scratch_refuse 'the path is relative' "$1"; return 1 ;;
    esac
    # `[ -L link/ ]` reads what the link names, so the slash goes first.
    while [ "$_scratch_path" != "${_scratch_path%/}" ]; do
        _scratch_path=${_scratch_path%/}
    done
    [ -n "$_scratch_path" ] || { _scratch_refuse 'the path is the root of the file system' "$1"; return 1; }
    case $_scratch_path/ in
        */../* | */./*) _scratch_refuse 'the path has a `.` or a `..` part' "$1"; return 1 ;;
    esac
    [ ! -L "$_scratch_path" ] || { _scratch_refuse 'the path is a link' "$1"; return 1; }
    [ -e "$_scratch_path" ] || return 0
    _scratch_parent=${_scratch_path%/*}
    _scratch_parent=$(cd -P "${_scratch_parent:-/}" 2>/dev/null && pwd -P) ||
        { _scratch_refuse 'its parent cannot be read' "$1"; return 1; }
    _scratch_at=${_scratch_parent%/}/${_scratch_path##*/}
    case $_scratch_at in
        *"$_scratch_nl"*) _scratch_refuse 'the path holds a line break' "$1"; return 1 ;;
    esac
}

# _scratch_covered PATH: is PATH, or a directory above it, registered?
_scratch_covered() {
    _scratch_up=$1
    while [ -n "$_scratch_up" ]; do
        case $_scratch_roots in
            *"$_scratch_nl$_scratch_up$_scratch_nl"*) return 0 ;;
        esac
        _scratch_up=${_scratch_up%/*}
    done
    return 1
}

scratch_root() {
    _scratch_resolve "${1-}" || return 1
    [ -n "$_scratch_at" ] && [ -d "$_scratch_at" ] ||
        { _scratch_refuse 'it is not a directory' "$1"; return 1; }
    _scratch_held=$(ls -A "$_scratch_at" 2>/dev/null) && [ -z "$_scratch_held" ] ||
        { _scratch_refuse '`mktemp -d` did not just make it, and it is not empty' "$1"; return 1; }
    if ! _scratch_covered "$_scratch_at"; then
        _scratch_tmp=$(cd -P "${TMPDIR:-/tmp}" 2>/dev/null && pwd -P) ||
            { _scratch_refuse 'the temporary directory cannot be read' "$1"; return 1; }
        [ "${_scratch_at%/*}" = "${_scratch_tmp%/}" ] ||
            { _scratch_refuse "it is not directly under ${TMPDIR:-/tmp}" "$1"; return 1; }
    fi
    _scratch_roots=$_scratch_roots$_scratch_at$_scratch_nl
}

scratch_ok() {
    _scratch_resolve "${1-}" || return 1
    [ -n "$_scratch_at" ] || return 0
    _scratch_covered "$_scratch_at" ||
        { _scratch_refuse 'it is under no directory that this process registered' "$1"; return 1; }
}

scratch_rm() {
    [ $# -gt 0 ] || { _scratch_refuse 'no path was given' ''; return 1; }
    _scratch_status=0
    for _scratch_arg in "$@"; do
        if scratch_ok "$_scratch_arg"; then
            [ -z "$_scratch_at" ] || rm -rf -- "$_scratch_at" || _scratch_status=1
        else
            _scratch_status=1
        fi
    done
    return "$_scratch_status"
}
