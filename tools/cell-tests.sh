#!/bin/sh
# The workspace's suite as a confined check runs it (formula 1h point 1): built with `--cfg fabrewk_cell`, which
# ignores each host test with its reason (one that needs nested confinement, the network, this repository's domain, the
# release toolchain or a terminal, none of which a check's cell has), with no network and the dependencies the cell
# reads; then how many it ignored for each reason. Its status is the suite's. `verify-part` runs every test, host
# tests included.
set -u
out="${TMPDIR:-/tmp}/cell-tests.out"
set -- --locked --offline --no-fail-fast ${FABREWK_JOBS:+-j "$FABREWK_JOBS"} \
    --config 'build.rustflags = ["--cfg", "fabrewk_cell"]' "$@"
# What cargo is given, as it is given: the jobs a test reads here are the ones the build used.
echo "cargo test $*"
cargo test "$@" >"$out" 2>&1
status=$?
cat "$out"
echo
echo "Host tests ignored in the cell, by reason:"
sed -n 's/^test .* \.\.\. ignored, host: //p' "$out" | sort | uniq -c
exit "$status"
