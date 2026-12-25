#!/bin/bash
# Mock alerter binary that reports the arguments it was given, one per line.
# --remove discards stdout, so for that they go to stderr with a failing exit
# status, which surfaces them in AlerterError::Runtime.

if [[ "$1" == "--remove" ]]; then
    printf '%s\n' "$@" >&2
    exit 1
fi

printf '%s\n' "$@"
