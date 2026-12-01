---
name: verify-part
description: Runs Fabrewk's verification of a part or a cut on the machine at hand - the suites, the crash suite, the clean clone, the musl release build, the size counter, clippy, rustfmt, cargo deny, and cargo mutants - inside the limits the machine declares, frees disk before and after, and reports the results as the record expects. Use when a part's code is ready for review or closing, after a review's corrections, when a mutation run is due, or at a cut's close.
---

> **Fabrewk skill (part 7s, D-060; split by formula 1g point 6; its keys by formula 1h point 3).** Its method only:
> this machine's figures are what Fabrewk detects of it and what its private folder declares, which no agent reads;
> `fabrewk config --json` shows both: `host.values` (detected, with how and when), `host.limits` (each heavy run's
> limits) and the keys `host.*` (source `declared`). `RULES.md` and the maestro's authorization come first.
> Everything here runs under `target/`; nothing is installed.

# Verify a part

A part or a cut closes only with: tests green in a clean clone, the crash suite green, the musl release build,
`budget check` passing, `clippy` and `fmt` clean, `cargo deny` clean, and every mutant caught or declared equivalent.

## This machine's limits

Read them first, from `fabrewk config --json`, and keep to them in every command below:

- `host.environment`: the variables every build and suite runs with (the toolchain's, in the order given; `$PATH`
  stands for the `PATH` before). `cargo +<msrv>` needs a toolchain manager that takes `+<toolchain>` first on `PATH`;
  this key says how this machine puts it there.
- `host.scope`: the command every heavy run is wrapped in; `{memoryMegabytes}` in it stands for that run's memory.
- `host.limits`: each kind of heavy run's limits (`suite`, `build`, `mutation`, `review`), derived from the memory and
  cores detected and only lowered by what the private folder declares (`host.runs.<kind>.*`): `memoryMegabytes`, the
  memory of its scope; `jobs`, its build jobs (`-j`); `parallel`, how many of its kind run at once; `minutes`,
  `testSeconds` and `buildSeconds`, its time limits; `processMegabytes`, the virtual memory each of its processes may
  map. A limit with no value is not set on this machine.
- `host.values`: what Fabrewk detects (memory, cores, free space, whether the temporary folder is held in memory,
  snapshots, btrfs space), each with how and when.
- `host.cleanup.<name>`: the routines that free disk, each with who runs it.

Heavy runs never overlap: one at a time, whatever its kind, unless its `parallel` lets more of the same kind run
together. A limit never widens a permission. A machine that declares nothing runs with what is derived.

## The checks, in order

From the repository's root, each in `host.scope` with the memory and `-j` jobs of the `suite` limits (the release
build, the `build` limits), and `host.environment`:

    cargo +<msrv> test --locked
    cargo +<msrv> test --locked -p fabrewk-core -p fabrewk --features fault-injection --test crash --test faults
    cargo +<msrv> build --release --locked --target aarch64-unknown-linux-musl -p fabrewk
    cargo run --locked -p budget -- check --binary target/aarch64-unknown-linux-musl/release/fabrewk
    cargo +<msrv> clippy --workspace --all-targets --locked -- -D warnings
    cargo +<msrv> clippy --workspace --all-targets --locked --features fabrewk-core/fault-injection -- -D warnings
    cargo +<msrv> fmt --check
    cargo deny --offline check licenses advisories

`<msrv>` is the MSRV of `tools/budget/src/budget.rs`. The first suite runs every test, the host tests included: those
that need what a check's cell withholds (nested confinement, with `bwrap`, `pasta`, `socat` and `python3`; the network;
this repository's domain; the release toolchain; a terminal). A confined check runs the same suite with them ignored and
counted by reason (`tools/cell-tests.sh`). The release build needs the toolchain's `aarch64-unknown-linux-musl` target.
Also check that the release binary's `--version --json` lists no feature. Write down what `budget check` prints (counted
lines of the core against its ceiling, direct runtime crates, crates in the release build, the binary's size): the
record carries it, and a change of the ceiling is a maestro's decision (R10).

## The clean clone

The acceptance is "green in a clean clone", not in the working tree. Commit first, then:

    git clone -q . target/clean-<part>
    cd target/clean-<part>

and run every check above there, the same way. Record the commit the clone was made from.

## Mutation

A mutation run is the heaviest job: alone, in `host.scope` with the `mutation` limits. When `host.values` shows the
temporary folder held in memory, it runs with `TMPDIR` on disk, in `target/mutants-tmp/`. Inside the scope, the shell's
virtual memory limit (`-v`, in kibibytes) caps each process at the `mutation` limit `processMegabytes`. Before starting,
look for what earlier runs left: `systemctl --user list-units --type=scope` lists the scopes of `systemd-run`; stop each
one an earlier run or suite left, never one in use. Then `pgrep -a pasta`: a `pasta` whose `--netns` is
`/proc/<pid>/ns/net` with no `/proc/<pid>` left is the idle helper of a cell that was killed (the backend's declared
residual `network-helper`, part 9a); end it with `kill`, and report it. Any other `pasta` is not Fabrewk's and is left
alone.

Write the part's diff: `git diff <start>..HEAD > target/<part>.diff`.

**Choose the suites.** For each file the diff touches, name the suites that exercise it: its crate's unit tests and
the integration tests that call it (`--test <name>`). Add the crash suite (`--features fabrewk-core/fault-injection
--test crash --test faults`) only when the diff touches code it injects faults into. Write down the choice and why
each suite is in it.

**Check them green by hand.** Run exactly those suites on the unmutated tree, in the same scope, and record that they
pass. This check replaces cargo mutants' baseline. Since 27.1 the baseline runs only the mutated packages' tests, so
it does not show that the chosen suites pass. A baseline of the whole workspace with the crash suite does not fit the
time limit.

**Test each mutant against those suites only:**

    cargo mutants --package <each package the diff mutates> --baseline skip \
      --in-diff target/<part>.diff --output target/mutants-<part> \
      -j <parallel> --jobserver-tasks <jobs> --timeout <testSeconds> --build-timeout <buildSeconds> \
      --cargo-test-arg=--test --cargo-test-arg=<suite> ...

The jobs and both timeouts come from the `mutation` limits. With `--baseline skip` there is no measured time for cargo
mutants to derive timeouts from, so both are given explicitly.

**Run the survivors against the full suite.** Run again in the same output folder with `--iterate --test-workspace
true --features fabrewk-core/fault-injection`. `--iterate` skips the mutants already caught or unviable. Only a
mutant the full suite also misses counts as missed.

`--in-diff` limits a run to the part; a full run drops it. When the code changed since the last run, write the part's
diff again first, against the working tree, so that `--in-diff` finds the lines where they now are. When the part
touches `tools/budget/`, a second run for the counter, without the feature (it does not depend on the core), chosen
and checked the same way: `cargo mutants --package budget --in-diff target/<part>.diff --output
target/mutants-<part>-budget`.

For each missed mutant: add the assertion or case that kills it, or simplify the code so it no longer exists, or declare
it equivalent with the reason (why no input can tell the mutant from the original). Timeouts are loops caught by the
timeout, not misses; a timeout of a run with `-j` above 1 is run again alone before it is counted. The record lists
every declared equivalent.

## Disk, before and after

Before a heavy run and after it, and at every cut's close, compare the free space with what the next runs need
(`host.values`: the free space where the repository and the temporary folder live, and btrfs's unallocated space and
the space free inside its data and metadata). Then:

- Remove what earlier parts left under `target/` once their cut is accepted: clean clones (`clean-*`), review
  directories (`review-*`), mutation outputs (`mutants-*`) and `target/mutants-tmp/`'s contents.
- Run each `host.cleanup.<name>` whose `by` is `agent`: first as it shows what it would remove (its dry run, when it
  has one), then as declared; report what it freed.
- Never run one whose `by` is `maestro`. At a cut's close, tell the maestro in the chat whether it is worth running
  now and whether it is safe: what it would remove, and whether any of it is a cache the next cut needs (a build, a
  toolchain, a package a test or the confinement uses), so that running it costs no rebuild and no agent's budget.

## After

- Report in the record (the cut's report, or the session's provenance entry): the clean clone's commit, the number of
  tests, each check's result, the measure of `budget check`, the mutation figures (mutants, missed, timeouts,
  declared equivalents with their reasons), and the free space before and after. A check that fails is reported with
  its output, never retried silently.
- A limit this machine needed that it does not declare (a run that exhausted its memory, a disk that filled) is a
  lesson for this machine (alambique 6.51): propose it to the maestro in the chat, with its cause; no agent writes it.
