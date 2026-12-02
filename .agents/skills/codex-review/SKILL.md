---
name: codex-review
description: Launches and records Codex's independent review of a part or a cut of Fabrewk - a disposable clone under target/, a copy of the Cargo registry, codex exec in the scope the machine declares with no network, a prompt scoped to correctness and coverage of the change, and each pass recorded with its confirmed blocking findings. Use when a part's or a cut's code or documents are ready for Codex's review, or for a re-check after corrections.
---

> **Fabrewk skill (part 7s, D-060; split by formula 1g point 6; its keys by formula 1h point 3; the platforms by the
> projected point 7).** Its method only:
> this machine's figures (the review's scope and limits, the toolchain's environment, where the Cargo registry is)
> are what Fabrewk detects of it and what its private folder declares, which no agent reads; `fabrewk config --json`
> shows both: `host.values`, `host.limits` and the keys `host.*` (source `declared`). `RULES.md` and the maestro's
> authorization come first: the formula names the reviewer, model and effort. Everything here runs under `target/`;
> nothing is installed.

# Codex's review of a part

## Before launching

- Commit the part. Codex reviews a commit, never a working tree with uncommitted edits.
- Run `verify-part`'s checks first: a review spent on a failing suite is wasted.
- Read this machine's limits (`host.limits` and `host.*` in `fabrewk config --json`): a review is a heavy job,
  alone, in `host.scope` with the memory of the `review` limits.
- Use the integrator's own review first when it helps (`differential-review`, `sharp-edges`): a finding fixed before
  the pass saves a pass.

## The review directory

    d=target/review-<part>
    mkdir -p $d/cargo-home
    git clone -q . $d/repo
    cp -r <registry> $d/cargo-home/

where `<registry>` is the path `host.reads` gives for the folder `.cargo/registry` (`.cargo/registry=<path>`), or, when
it gives none, `$CARGO_HOME/registry` of `host.environment`'s `CARGO_HOME`, so that `$d/cargo-home/registry` holds the
crates the lock file needs and Codex builds offline. A new pass on corrections updates `$d/repo` with `git -C $d/repo
pull -q` (or a fresh clone) and keeps the earlier reports.

## The prompt

Write `$d/prompt-<n>.md`. What has worked best (R-022): a review of correctness and coverage, scoped to the change and
to the decisions that fix it. It says:

- That Codex works only inside `$d`; the repository is `repo/`, a disposable clone; `cargo-home/` the registry copy;
  there is no network; it commits nothing, edits no tracked file, and puts scratch files under `repo/target/review/`.
- How to build and test, in bash: `host.environment`'s variables, with `CARGO_HOME=$PWD/cargo-home` and
  `CARGO_NET_OFFLINE=true` in place of its `CARGO_HOME` (the toolchain's shims stay where it puts them), then `cd repo
  && cargo +<msrv> test --locked` and the crash suite with `--features fault-injection`. A binary run by hand runs in
  a fixture repository under `repo/target/review/`, with `HOME` and `XDG_CONFIG_HOME` pointing there, never in a real
  home.
- The change: `git diff <start>..HEAD` in `repo/`, and the decisions that fixed its scope, to be read.
- The requirements and criteria the part delivers: the formula's subphase and its points, and what of
  `core-specification.md` it keeps or supersedes, by section and key.
- What is not in the part, and which later part or subphase has it, so Codex does not report it as missing.
- That an interpretation written in the specification or the formula, or approved by the maestro, may be challenged
  only if it contradicts a requirement, a past-defect case or an acceptance criterion, citing which.
- What to look for, in order of importance, specific to the part.
- That what the change ties to one system is kept apart (alambique 6.46; the formula's projected platforms, point 7):
  each piece that depends on the platform says which system it is for and lives in that system's module, apart from
  what every system shares, and on a system it does not reach yet the feature says so instead of guessing. A piece
  that mixes them, or that assumes this machine's system, file system or architecture, is a finding; the ports
  themselves are not in the part unless the formula puts them there.
- The form of each finding: an identifier continuing the part's numbering (`F1G-n` for subphase 1g), blocking or not,
  file and line, a concrete failing input or scenario (a command to reproduce it is best), and what it violates; no
  style findings; a last line `accept` if no blocking finding is confirmed, `reject` otherwise; the report written to
  `repo/target/review/report.md` and printed as the final answer.

A re-check pass names the earlier reports, the corrections' commits, and asks Codex to confirm each earlier finding
closed and to look for new ones in the corrections' scope.

## The launch

From `$d`, inside this repository (alambique 6.38: Codex is launched inside a repository, never in a folder that holds
several), wrapped in `host.scope` with the `review` memory:

    cd $d
    <host.scope> codex exec --json -m <model> -c model_reasoning_effort='"<effort>"' -s workspace-write \
      -C "$PWD" "$(cat prompt-<n>.md)" < /dev/null > pass-<n>.jsonl 2> pass-<n>.err

with the model and effort the formula names. Standard input is closed; `workspace-write` keeps Codex's writes inside
`$d` and gives it no network. Run it in the background and wait for it to end; a pass takes several minutes. Then
read the last `agent_message` of `pass-<n>.jsonl` and `repo/target/review/report.md`, and `pass-<n>.err` for a quota
or sandbox failure: a pass cut short is run again, never counted as an accept.

## After each pass

- Check every finding yourself before correcting: reproduce it, or show why it does not hold. A finding is confirmed
  when it reproduces or the code plainly contradicts what it cites.
- For each confirmed finding: a test that fails without the correction, then the correction, then that test passing.
  Commit the corrections of a pass together, naming the findings.
- Record per pass: the commit reviewed, the confirmed blocking findings with their keys and a few words each, and
  whether each new test failed without its correction. The formula's rule applies: before each retry the progress
  measure is fixed (confirmed blocking findings and criteria met); two retries without progress bring the maestro
  alternatives; acceptance criteria are never changed to pass.
- Codex's model and CLI version go in the record (`codex --version`; the stream names no model).

## Cleaning up

When the part is accepted, remove `$d` (a review directory with its clone and registry copy is several GB after the
builds), and anything Codex left in the temporary folder (`host.values` shows whether it is held in memory).
