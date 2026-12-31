#!/usr/bin/env bash
# Runs a command, and when it fails shows what went wrong on the page of the run, where nobody has to look through the
# log for it. GitHub shows ten of these at most.
#
# Usage: run.sh <command> [arguments]

log=$(mktemp)
"$@" 2>&1 | tee "$log"
result=${PIPESTATUS[0]}
if [ "$result" != 0 ]; then
  tr -d '\r' < "$log" | sed $'s/\x1b\\[[0-9;]*m//g' | awk '
    /panicked at/ { place = $0; getline; print place " " $0; next }
    /^error/ && !/could not compile|test failed|target.* failed/ { what = $0; getline; print what " " $0; next }
    /^test .* FAILED$/ { print }
  ' | sort -u | head -10 | sed 's/^/::error::/'
fi
exit "$result"
