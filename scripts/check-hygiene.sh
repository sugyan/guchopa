#!/bin/sh
# Checks that nothing private or machine-specific has slipped into the
# repository.
#
# Tracked files and commit messages are searched for links to private
# assistant sessions, session identifiers, absolute paths of a local machine,
# names of AI models and e-mail addresses other than the one in the co-author
# trailer. In addition, every commit message has to end with that trailer.
#
# Usage: scripts/check-hygiene.sh [<revision range>]
#
# The optional argument limits the commits whose messages are checked; the
# default is every commit reachable from HEAD. Each finding is printed as
# "<check>: <file>:<line>:<text>" or "<check>: commit <hash>: <text>". The
# exit status is 0 when nothing was found and 1 when there are findings; any
# other status means that a check could not run.
#
# The patterns are assembled from fragments so that this file passes its own
# checks.

set -eu

cd "$(git rev-parse --show-toplevel)"

range=${1:-HEAD}
trailer='Co-Authored-By: Claude <noreply@anthropic.com>'
allowed_address='noreply@anthropic.com'

# Extended regular expressions. A path only counts when it starts a word, so
# that a relative path or a URL with the same directory names is left alone.
session_link='claude''[.]ai'
session_trailer='claude-''session'
model_name='(^|[^a-z])(claude|opus|sonnet|haiku|fable|mythos)[ -]?[0-9]'
session_id='session''_([0-9][0-9A-Za-z]{3,}|[0-9A-Za-z]{16,})'
local_path='(^|[^A-Za-z0-9_.~-])/(home|root|tmp|Users)/'

status=0

# Prints every line of $2 with the name of the check, $1, in front of it and
# records the failure.
report() {
    [ -n "$2" ] || return 0
    printf '%s\n' "$2" | while IFS= read -r finding; do
        printf '%s: %s\n' "$1" "$finding"
    done
    status=1
}

# Turns the status of a search, $1, into success unless the search itself
# went wrong: a search that matches nothing ends with status 1.
searched() {
    [ "$1" -le 1 ] && return 0
    echo "check-hygiene: a search failed" >&2
    return 2
}

# Lines of tracked text files that match the pattern $2, as "file:line:text".
# $1 holds the options that select the kind of match: -E, or -Ei to ignore
# case.
in_files() {
    git grep -n -I "$1" -e "$2" -- . || searched $?
}

# Lines of the commit messages that match the pattern $2; the options in $1
# are those of in_files.
in_messages() {
    printf '%s\n' "$messages" | grep "$1" -e "$2" || searched $?
}

# Keeps the lines of $1 that hold an e-mail address other than the allowed
# one.
with_foreign_address() {
    printf '%s\n' "$1" | awk -v allowed="$allowed_address" '
        {
            rest = $0
            while (match(rest, /[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+([.][A-Za-z0-9-]+)*[.][A-Za-z][A-Za-z]+/)) {
                if (substr(rest, RSTART, RLENGTH) != allowed) {
                    print
                    break
                }
                rest = substr(rest, RSTART + RLENGTH)
            }
        }'
}

# Runs the check named $1 with the options $2 and the pattern $3 on the
# tracked files and on the commit messages.
check() {
    found=$(in_files "$2" "$3")
    report "$1" "$found"
    found=$(in_messages "$2" "$3")
    report "$1" "$found"
}

# The commit messages in the range, with the abbreviated hash of each commit
# on a line of its own that starts with a control character.
log=''
if git rev-parse --verify --quiet HEAD >/dev/null; then
    log=$(git log --format='%x01%h%n%B' "$range")
fi

# Every line of every commit message, as "commit <hash>: <text>".
messages=$(printf '%s\n' "$log" | awk '
    substr($0, 1, 1) == "\001" { hash = substr($0, 2); next }
    hash != "" { print "commit " hash ": " $0 }')

check 'session link' -Ei "$session_link"
check 'session trailer' -Ei "$session_trailer"
check 'session id' -E "$session_id"
check 'local path' -E "$local_path"
check 'model name' -Ei "$model_name"

found=$(in_files -E '@')
report 'e-mail address' "$(with_foreign_address "$found")"
found=$(in_messages -E '@')
report 'e-mail address' "$(with_foreign_address "$found")"

# The last non-empty line of every commit message has to be the trailer.
found=$(printf '%s\n' "$log" | awk -v trailer="$trailer" '
    function finish() {
        if (hash != "" && last != trailer) print "commit " hash ": " last
    }
    substr($0, 1, 1) == "\001" { finish(); hash = substr($0, 2); last = ""; next }
    NF { last = $0 }
    END { finish() }')
report 'missing trailer' "$found"

if [ "$status" -eq 0 ]; then
    echo "check-hygiene: nothing found"
else
    echo "check-hygiene: forbidden content found" >&2
fi
exit "$status"
