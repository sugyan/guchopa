#!/bin/sh
# Checks that nothing private or machine-specific has slipped into the
# repository.
#
# The tracked files, the commit messages and the lines that the commits added
# are searched for links to private sessions, paths of a local machine, stray
# e-mail addresses and the attribution lines of coding tools. The added lines
# count because a line that a later commit removes stays in the history.
#
# Every tracked file is searched as text, whatever its attributes say, and
# so is every patch. Control characters are dropped first: a text in UTF-16
# is found like one in UTF-8, and the settings of git that leave out the
# patch of the first commit or of a merge are overridden.
#
# Usage: scripts/check-hygiene.sh [<revision range>]
#
# The optional argument limits the commits whose messages and added lines are
# checked; the default is every commit reachable from HEAD. The tracked files
# are always checked as they are now. Each finding is printed as
#
#     <check>: <file>:<line>:<text>       in a tracked file
#     <check>: commit <hash>: <text>      in a commit message
#     <check>: commit <hash>: <file>: <text>
#                                         in a line that the commit added
#
# The exit status is 0 when nothing was found and 1 when there are findings;
# any other status means that a check could not run.
#
# The patterns are assembled from fragments so that this file passes its own
# checks.

set -eu

# Bytes rather than characters, so that the search does not depend on the
# encoding of a file or on the language of the user.
LC_ALL=C
export LC_ALL

cd "$(git rev-parse --show-toplevel)"

range=${1:-HEAD}

# Extended regular expressions. The identifiers and the paths are matched as
# they are written; the other patterns ignore the case.
#
# A link to a session of an assistant, the commit trailer that carries such a
# link, and the identifier of a session.
session_link='claude''[.]ai|claude-''session'
session_id='session''_([0-9][0-9A-Za-z]{3,}|[0-9A-Za-z]{16,})'
# What coding tools sign their work with: the line that names the tool with
# a link, links to the sites of a vendor, and the names of models. A model
# counts with a version number, or without one behind the name of its vendor.
vendor='(claude|anthro''pic)'
family='(opus|sonnet|haiku|fable|mythos)'
attribution='gener''ated with +(\[[^]]*\]\(https?:|claude)'
attribution="$attribution|"'claude''[.]com|(//|[.])anthro''pic[.](com|ai)'
attribution="$attribution|(^|[^a-z])($vendor|$family)[ -]?[0-9]|$vendor[ -]+$family"
# A path only counts when it starts a word, so that a relative path or a URL
# with the same directory names is left alone. The directories that hold
# nothing but local files also count without anything below them.
local_path='(^|[^A-Za-z0-9_.~-])/((home|Users|opt)/|(root|tmp)([^A-Za-z0-9_-]|$))'

# The only e-mail address that may appear. It stands in commit trailers and
# belongs to nobody.
allowed_address='noreply@anthropic.com'
# The domain of the addresses that GitHub gives to accounts and bots so that
# their commits name no mailbox, such as that of the GitHub Actions bot.
allowed_domain='users.noreply.github.com'

status=0

# Prints every line of $2 with the name of the check, $1, in front of it and
# records the failure. A finding that repeats is printed once: a merge can
# add the same line with respect to each of its parents.
report() {
    [ -n "$2" ] || return 0
    printf '%s\n' "$2" | awk -v check="$1" '!seen[$0]++ { print check ": " $0 }'
    status=1
}

# Turns the status of a search, $1, into success unless the search itself
# went wrong: a search that matches nothing ends with status 1.
searched() {
    [ "$1" -le 1 ] && return 0
    echo "check-hygiene: a search failed" >&2
    return 2
}

# Prints the lines that match the pattern $2: those of the tracked files as
# "file:line:text", and then those of the history. $1 holds the options
# that select the kind of match: -E, or -Ei to ignore the case.
search() {
    grep "$1" -e "$2" "$work/lines" || searched $?
}

# Runs the check named $1 with the options $2 and the pattern $3.
check() {
    found=$(search "$2" "$3")
    report "$1" "$found"
}

# Keeps the lines of the input that hold an e-mail address, other than the
# allowed one and those of the allowed domain. The name of a bot ends in a
# word in brackets, such as [bot], and is part of its address. An address of
# the allowed domain only passes when the domain ends it: what goes on with
# another "@" belongs somewhere else. Two things look like an address and are
# none: the name of an image for dense displays, such as icon@2x.png, and the
# user of a remote repository, such as git@example.org:owner/repository.git.
with_foreign_address() {
    awk -v allowed="$allowed_address" -v domain="$allowed_domain" '
        function harmless(address, next_char,    host) {
            host = substr(address, index(address, "@") + 1)
            return address == allowed \
                || (tolower(host) == domain && next_char != "@") \
                || host ~ /^[0-9]+x[.][A-Za-z0-9]+$/ \
                || (address ~ /^git@/ && (next_char == ":" || next_char == "/"))
        }
        {
            rest = $0
            while (match(rest, /[A-Za-z0-9._%+-]+(\[[A-Za-z0-9._%+-]+\])?@[A-Za-z0-9-]+([.][A-Za-z0-9-]+)*[.][A-Za-z][A-Za-z]+/)) {
                address = substr(rest, RSTART, RLENGTH)
                rest = substr(rest, RSTART + RLENGTH)
                if (!harmless(address, substr(rest, 1, 1))) {
                    print
                    break
                }
            }
        }'
}

# The lines to search are collected once, in a file: every line of the
# tracked files as "file:line:text", every line of the commit messages in
# the range as "commit <hash>: <text>", and every line that a commit added
# as "commit <hash>: <file>: <text>".
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
trap 'exit 2' HUP INT TERM

# The empty pattern matches every line. The option -a reads a file as text
# even when an attribute or its content makes it binary for git, and the
# other settings keep the lines in the form "file:line:text".
git -c grep.column=false grep -n -a --no-color -e '' -- . >"$work/found" ||
    searched $?

# In the output of git log, every commit starts with a line that holds a NUL
# character and the abbreviated hash. No commit message and no line of a
# patch starts like that, so nothing in the history can pass for the start
# of a commit. Awk programs do not all read a NUL character, so it travels
# as the control character 1, and what was that character before becomes
# the control character 2.
marked() {
    tr '\000\001' '\001\002'
}

if git rev-parse --verify --quiet HEAD >/dev/null; then
    # Fails here, with the message of git, when the range does not exist.
    git rev-list --quiet "$range" --

    git log --format='%x00%h%n%B' "$range" -- | marked |
        awk '
            substr($0, 1, 1) == "\001" { hash = substr($0, 2); next }
            NF { print "commit " hash ": " $0 }
        ' >>"$work/found"

    # The patches, with the settings of the user out of the way: that of
    # the first commit is shown as well, a merge is compared with each of
    # its parents, and every file is compared as text.
    git -c log.showRoot=true -c log.diffMerges=separate log -m -p --text \
        --no-color --no-ext-diff --no-textconv --no-prefix \
        --format='%x00%h' "$range" -- | marked |
        awk '
            # The number of lines that a hunk spans on one side, from "-3,7"
            # or "+3,7"; a missing number stands for one line.
            function span(side,    parts) {
                return split(side, parts, ",") > 1 ? parts[2] + 0 : 1
            }
            # Inside a hunk, where old and new count the lines that are left
            # of it on each side. Only there is the first character of a line
            # a mark; an added line that starts with "++ " is no file header.
            old + new > 0 {
                mark = substr($0, 1, 1)
                if (mark == "+") {
                    new--
                    print "commit " hash ": " file ": " substr($0, 2)
                } else if (mark == "-") {
                    old--
                } else if (mark == " " || mark == "") {
                    # Git can be set up to leave out the mark of a line that
                    # is empty and unchanged.
                    old--
                    new--
                }
                next
            }
            substr($0, 1, 1) == "\001" { hash = substr($0, 2); next }
            substr($0, 1, 4) == "+++ " {
                file = substr($0, 5)
                sub(/\t$/, "", file)
                next
            }
            substr($0, 1, 3) == "@@ " { old = span($2); new = span($3) }
        ' >>"$work/found"
fi

# Without the control characters other than the tab, a text in UTF-16 reads
# like one in ASCII as far as the patterns go, and a finding in a binary
# file does no harm when it is printed.
tr -d '\000-\010\013-\037\177' <"$work/found" >"$work/lines"

check 'session link' -Ei "$session_link"
check 'session id' -E "$session_id"
check 'tool attribution' -Ei "$attribution"
check 'local path' -E "$local_path"

found=$(search -E '@')
found=$(printf '%s\n' "$found" | with_foreign_address)
report 'e-mail address' "$found"

if [ "$status" -eq 0 ]; then
    echo "check-hygiene: nothing found"
else
    echo "check-hygiene: forbidden content found" >&2
fi
exit "$status"
