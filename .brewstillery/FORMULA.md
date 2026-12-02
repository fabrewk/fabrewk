# Fabrewk formula

The formula is the project's roadmap: the phases, subphases and cuts the integrator proposes from the alambique, which
the maestro approves with their signature and the agents follow to the letter (alambique section 2, 6.24). The
alambique says what Fabrewk must be; this file says in what order it is built, by whom, within what bounds, and how
each piece is known to be done. A change to it is the integrator's proposal, approved again by the maestro.

## How it works

- **The maestro and the integrator.** The maestro brings the ideas, authorizes or changes them in the fermento or
  the chat, and verifies what was done. The integrator does all the technical work, unhindered and clean, and keeps
  the record, the binaries and the repository congruent at all times: every change committed, and the Fabrewk in use
  built from the repository's commit and reading its record.
- **Approval.** The maestro's signature on this file authorizes every phase in it. Inside a phase, the agents build,
  review, verify and integrate without another signature or command from the maestro. What changes scope, risk,
  resources or providers comes back as an edit of this file or of the alambique, signed again.
- **Cuts.** Each subphase ends at a cut. At a cut the integrator gives the maestro, in chat, a summary in prose of
  what was done, its evidence and its measures, understandable without opening a file or reading an internal key; the
  maestro audits it and accepts it, rejects it or asks for changes, in chat or in their fermento. Their answer is
  their recorded move, and no cut opens while the previous one is not accepted. Until 1d records it, the maestro's
  answer in chat is its evidence.
- **Acceptance.** A piece is accepted by verification against its criteria: its tests in a clean clone (the skill
  `verify-part`), the past-defect cases, and an independent review by an agent of another provider. An agent never
  changes a criterion to make it pass. A cut that does not pass is corrected and retried; it never ends the project.
  Before each retry the progress measure is fixed (confirmed blocking findings and criteria met); two retries without
  progress bring the maestro alternatives (reduce scope, change the design, replace a component).
- **Requirements.** `bootstrap/core-specification.md` stays the reference specification. Where a phase changes a
  requirement, the phase states the new one here with its criterion, and it supersedes the requirement it names.
- **Who.** The integrator is Claude Code (Opus 5.5, effort high). The reviewer is Codex (GPT-6.2 Sol, effort high),
  launched outside Fabrewk (skill `codex-review`) until Fabrewk dispatches its own reviews. Each subphase runs in its
  own chat, started from `STATUS.md`.

## Approving this formula before phase 1 exists

Fabrewk 0.2.0 cannot record a formula's approval. Until subphase 1a builds it, the approval is the maestro's signed
commit of this file, alone, made with their key (D-108's), verifiable with `git verify-commit` against the policy's
allowed signers. Subphase 1a imports that commit into the record as the formula's first approval, with no new
signature.

## Phase 1: the authority model in Fabrewk

The model the alambique now holds (section 2, 6.7, 6.8, 6.12, 6.16, 6.24, 6.45, 6.53) is built into Fabrewk. Fabrewk cannot
build it with its own tools, since their guards are what changes, so, as 6.53 builds a toolchain, the integrator
builds it by hand in this repository, in commits of its own outside the domain, and each cut is measured as the
pilot measures (the manual arm, D-111 point 2). Its release, 0.3.0, needs an extraordinary authorization: the maestro
gives it from the chat and confirms the signature of its tag as 1d builds it; the integrator prepares everything else.

### 1a. The formula in the record

1. `FORMULA.md` is part of the domain: `fabrewk check` no longer reports it as an unknown entry. A project has no
   formula until its integrator proposes one; the installation writes none.
2. A formula edit is a proposal, as an alambique edit is, and a maestro approves it with one signed move. The record
   keeps each approved version by its digest.
3. The approval made by the bridge above is imported as the formula's first approval, verified against the maestro's
   key in the policy in force; a commit not signed by that key is refused.
4. A formula changed since its last approval stops every run until it is approved (as `ALAMBIQUE_UNAPPROVED` does);
   `check` reports it.
5. `fabrewk status` and `STATUS.md` show the formula's state, the phase and cut in progress and what waits for the
   maestro; `STATUS.md` names `FORMULA.md` as what an agent reads next.

Criterion: tests for each point, the import tested with a signed commit, an unsigned one and one signed by another
key; `check` clean on this repository with `FORMULA.md` approved.

### 1b. Autonomy inside the approved formula

1. Each phase of the formula declares bounds Fabrewk can check: the paths it may change, its budget (dispatches,
   minutes, tokens where the tool reports them), its providers, its build and review profiles and its checks.
2. Inside those bounds an agent proposes, authorizes, runs and integrates tasks. The record names the agent as the
   actor and cites the formula approval that allows the move; no words and no signature are asked.
3. A move beyond the bounds is refused with a code of its own, naming the bound, and waits for a signed edit.
4. A task is accepted when its required checks pass and an independent review accepts the same candidate; it is
   then integrated with no person's move.
5. The person's moves that remain are approving the alambique and the formula, adopting the policy, and
   extraordinary authorizations (a widening, a release). Each is one short command with its subject, which asks for
   the person's words when they are not given, and is refused inside an agent as today.
6. The base rules (`RULES.md`) say the same: rule 1 names the alambique as the authority of substance and the approved
   formula as what agents follow; rule 7 lists only the moves of point 5.

Supersedes: REQ-TASK-4 and the signed `authorize`, `run`, `accept`, `reject` and `close` of section 5 of the
specification, for work inside an approved formula. Criterion: the whole task cycle in a fixture under an approved
formula with no person's move; each bound exceeded refused; the remaining person's moves still refused inside an
agent.

### 1c. The simplified fermento

1. The fermento is written and read by both: the maintainer's part under a line `MAESTRO:`, the agent's under a line
   `AGENTE:`, as the catalogue renders them in the maintainer's interaction language, each alone on its line and once
   outside code blocks; otherwise the sweep stops without writing (6.7).
2. The header the installation writes is reduced to what a maintainer needs to start.
3. The first sweep of a fermento with the current separator converts it once, the maintainer's input kept byte for
   byte.
4. The answer is plain prose; a proposal is shown with what it changes and what approving it does, with no command
   line full of flags.

Criterion: sweep tests on both forms, the conversion included; this repository's fermento converted with its input
unchanged.

### 1d. The maestro's moves from the chat

1. A maestro makes every move of theirs from the chat or the fermento, in their own words: approving the alambique and
   the formula, adopting the policy, the extraordinary authorizations, discarding a proposal, and accepting, rejecting
   or asking for changes at a cut. The agent carries the move to Fabrewk with those words as given, and does not stop
   to ask the maestro for a command or a terminal.
2. The move is signed with the maestro's key, whose every use the maestro confirms outside the chat and the terminal:
   the SSH agent asks in a window of their system (a click, or the key's passphrase), or a hardware key asks for a
   touch. The passphrase and the private key never pass through the chat, the fermento or the agent; Fabrewk never
   asks for, reads or passes either. A move whose signature was not confirmed is refused with nothing written, saying
   what to set up.
3. Fabrewk knows a move is legitimate by its signature, verified against the maestro's key in the policy in force, as
   today: the words are the decision, the signature is who made it.
4. A cut's acceptance, rejection or request for changes is the maestro's recorded move; a cut opens only once the
   previous one is accepted.
5. Base rule 7 says that an agent carries a person's move with their words and never signs it.
6. This machine (Fedora 45, fish) is set up for it: the confirmation window installed and the maestro's key held by
   the SSH agent with a confirmation on each use. The integrator prepares it; what the maestro must do themself is said
   in prose and is at most a confirmation.

Supersedes 1b point 5's refusal of a person's move inside an agent, for a move made this way. Criterion: in a fixture,
each of those moves carried by an agent with the maestro's words and a key whose use needs a confirmation the test
gives or denies: recorded when confirmed, refused with nothing written when denied or absent; a cut refused while the
previous one is not accepted; on this machine, the next approval made from the chat.

### 1e. The fermento, an extension of the chat

1. The fermento's two parts are two headings, the maintainer's `## Maestro [input]` and the agent's
   `## Agente [output]`, as the catalogue renders them in the maintainer's language (`## Agent [output]` in English),
   each once outside code blocks; a fermento of the form 1c wrote is converted once by its first sweep, the
   maintainer's input kept byte for byte. Since the alambique (6.7) names the lines `MAESTRO:` and `AGENTE:`, 1e opens
   with the integrator's proposal of that edit, which the maestro approves from the chat (1d), and builds it after.
2. The fermento reaches the remotes with nothing of the maintainer's or the agent's in it. A sweep reads it as it
   stands, with no commit asked of the maintainer, and the record keeps what it answered; what is decided lives in the
   alambique and the formula.
3. The agent understands the maintainer's ideas whether they are numbered or not; its answer orders them, and a
   proposal is tied to the idea it answers by that idea's text, not by a number.
4. Approving a proposal does not depend on the maintainer's text still standing in the fermento.
5. The agent's part holds only its answer to the maintainer's input. The skills the tools load from outside the
   project are a check of the machine, not of the plan: `check` and `status` show them to the agent, and the agent
   tells the maestro in chat only when one bears the name of a skill the project approved.

Supersedes 1c point 1's lines, REQ-FER-2's numbered points as the only points, REQ-FER-3's committed input, REQ-FER-5's
check of the point and REQ-FER-10's place of the skills. Criterion: the 6.7 edit approved; sweep tests on both forms,
the conversion from 1c's included, with numbered and unnumbered ideas; a published fixture whose remote never
receives a fermento's text; a proposal approved after its idea was cleared from the fermento; this repository's
fermento converted with its input unchanged. The independent review's confirmation that its last two findings (F1E-16,
F1E-17) are closed, whose passes the reviewer's service cut short twice at the same point, is carried to 1f's first
review pass by the maestro's decision; 1e is accepted without it, each finding with a test that fails without its
correction.

### 1f. Commands for agents and people

1. Every command a person is shown pastes as it is in their declared shell, fish included: no placeholders between
   angle brackets, nothing to copy from another output (the import's frictions, fermento point 1).
2. Each reading command gives agents a compact form with stable fields; its size is measured and reported against
   the current `--json`.
3. Help says, for each person's move, what it does and what the words are for.
4. The README, in both languages, is the maintainer's entry (alambique 6.45): the analogy and the cycle in a few lines,
   the installation, and a one-line prompt that asks an agent to take over the project; no other command. What the
   agent follows while onboarding (the questions, the publication warning, what it never runs) Fabrewk prints to the
   agent, versioned and tested with it.
5. A proposal is recorded from the chat as from a fermento (alambique 6.8): the integrator gives, instead of an idea's
   passage, the maestro's words that ask for it, kept in the record with the proposal; the maestro approves it in the
   chat with the same signed move, and no fermento is written or read for it.
6. The fermento's answer tells the maintainer, at every sweep, each idea whose proposals are all decided, so that they
   delete it, while it stands.

Criterion: a test renders every printed command and parses it in sh and fish; the sizes measured; the README shows no
Fabrewk command but the installation's, and the onboarding instructions Fabrewk prints name only commands that exist and
leave every person's move to the maestro; a proposal recorded from the chat and approved with no fermento; an idea
whose proposals are all decided named in the answer as one to delete. 1f's first review pass also confirms F1E-16 and
F1E-17 closed (1e).

### 1g. Global and team extensions

The extensions the alambique now holds (section 2, 6.38, 6.51) and rule R1 are built into Fabrewk.

1. An extension is whatever an agent tool loads besides its model: skills, MCP servers, plugins, hooks, direct
   installations and any other. The global ones are the project's, each pinned to the version a maestro approved: the
   skills in `.brewstillery/skills/`, and every other one declared in the project file with its source and, by name
   only, what it needs on a machine. Neither holds a credential or a machine's data.
2. At onboarding and in each sweep, the integrator proposes the global extensions the alambique and the formula call
   for, each with its permissions, provenance, version and effects. The proposal is recorded as an alambique edit is
   and shown in the fermento's answer; approving it, a maestro's signed move from the chat (1d), writes the skill into
   `.brewstillery/skills/` or the declaration into the project file, and adopts it. No agent edits the project file
   (base rule 6).
3. From the domain, Fabrewk writes, in the place each supported tool (Claude Code and Codex) requires, the files with
   which that tool loads the adopted global extensions: declared, minimal, holding nothing of a machine. A clone loads
   them with nothing installed or configured by hand; Fabrewk never skips a confirmation the tool asks for on its own,
   such as trusting a folder, and says when a tool cannot load one. These files, as the skills' and subagents' folders
   in the domain, are Fabrewk's alone: every command that writes writes them again from the record and, in the mode that
   publishes the domain, commits them where they are Fabrewk's by their content; a version a person edits or stages
   there by hand is not kept, and `check` reports such a file missing, changed by hand, or not written by Fabrewk. A
   command stopped midway leaves them as they stood until the next command that writes: the record's own events are
   recovered as REQ-REG-10 says, and in the meantime `check` reports what of these files is missing or stale.
4. A machine's own extensions are detected in each tool's user folders and shown with the effective configuration
   (`config`, `check`, `status`), never touched or carried; Fabrewk warns when one bears a global's name or contradicts
   the project's rules. This widens 1e point 5 from skills to every kind of extension.
5. What a global extension needs on a machine (credentials, tokens, paths, installed versions, hardware limits) each
   machine puts in the tool's own store or in its private folder; `check` says what this machine lacks without
   reading or showing a secret.
6. `verify-part` and `codex-review` are split: their method stays a global skill with no figure of this machine, and
   this machine's memory, cores, limits, paths and toolchain go to its private folder, which Fabrewk reads and shows
   the agent as this machine's limits, so that the agent never reads the folder (6.38).
7. Rule R9 says that the tools load the approved skills themselves, through a rules proposal approved before the cut.
8. The integrator of a phase creates, changes and retires its subagents itself, with no signature, in its tool's own
   format and folder (`.claude/agents/` for Claude Code), as alambique 6.35 says. Their frame is the project file's
   ceiling, proposed and adopted as point 2 adopts a declaration (the tools, models and permission modes allowed, how
   many run at once, and what is never allowed: tools or permissions beyond the integrator's, a mode that skips the
   tool's confirmations, another provider, an extension not adopted), and the phase's bounds (1b point 1) for their
   paths and budget. Fabrewk does not write them: `check` and a cut's report read each definition against what its file
   declares of the frame (its tools, model, mode, skills and extensions), a field Fabrewk does not know counting as
   outside it, and report each one outside with a code of its own naming the bound; a cut is not reported while one
   stands. How many run at once, their paths, their budget and their use are cooperative controls: the tool runs them
   inside its own session, out of Fabrewk's sight, so the frame and the phase's bounds declare them, `config` shows them
   as cooperative, and the integrator reports in each cut's summary the subagents it used and what they spent, as the
   tool reports it. The record keeps each definition's digest at the cut's report. Once the cut is accepted the
   integrator retires them, and the next cut does not open while one stands. A permanent one a maestro approves is a
   global extension in `.brewstillery/agents/`, written by Fabrewk for each tool as point 3 says; points 3 and 4 report
   neither kind as foreign or as a machine's.

Criterion: in a published fixture, a skill, an MCP server and a hook proposed, approved and adopted, the files each
tool loads them from written, and a clean clone in which Claude Code and Codex find them with nothing set up by hand;
such a file changed by hand, one missing and one foreign reported; a machine's extension that bears a global's name
warned about and left as it was; a need missing reported, and a token in the private folder never printed;
`verify-part` and `codex-review` holding no figure of this machine and run on it with the limits `config` shows; a
phase's subagent inside the frame written with no signature and found by Claude Code in a clean clone, one beyond each
bound and one with a field Fabrewk does not know reported and the cut's report refused, and the next cut refused while
one stands; this repository's global extensions approved and adopted.

By the maestro's decision, the independent review's findings its eighth pass left (F1G-61, F1G-63, F1G-66, F1G-67 partly
closed; F1G-70 to F1G-78), chiefly the Claude adapter's reading of a subagent's frontmatter and of folders a link or a
permission hides, and the mutation of 1g's change beyond `globals.rs` and the Claude adapter, are carried to 1h's first
review pass; 1g is accepted without them, each finding it corrected with a test that fails without its correction.

### 1h. Checks that build Rust, the profiles, and the machine's data

1. A confined check can build and test this workspace with no network, its dependencies available read-only. The
   tests that need what a check's cell withholds (nested confinement, the network, this repository's domain, the
   release toolchain, a terminal) are the workspace's host tests: inside the cell each is ignored with its reason, and
   the check shows how many it ignored for each reason; outside the cell they run as every other test does, and
   `verify-part` runs them. The check's cell is not widened for them.
2. The project file declares the build and review profiles the phases name; the maestro adopts it (a signed move).
3. The machine's data, as alambique 6.51 has it. Fabrewk detects what it can of the machine itself: its memory (total
   and available), its cores, the free space where the repository and the temporary folder live, whether the
   temporary folder is held in memory, whether a snapshot configuration covers the subvolume that holds the
   repository, and the filesystem's unallocated space and the space free inside its data and metadata. `config`,
   `check` and `status` show each one as detected, with how and when it was detected. A heavy run's limits (its
   memory, its jobs, how many run at once) are derived from what is detected, and a declared value can only lower
   them. The private folder keeps only what detection cannot find: the toolchain's environment, the wrapper of a
   heavy run, the cleanup routines with who runs each, and, for each kind of heavy run (suite, build, mutation,
   review), its memory, jobs and timeouts; each is a key with its own form. `host.notes` is removed: each of today's
   notes becomes one of those keys, a detected value, a tool the project's profiles require (point 2, through
   `detect`), or a line of the method in `verify-part` or `codex-review`, and `check` reports a private folder that
   still holds `host.notes`, saying what each note becomes. The maestro writes nothing in that folder: Fabrewk writes
   it when the maestro confirms in the chat what the integrator proposes, with a signed move carried as 1d carries
   one. The machine's lessons follow 6.51: the agent proposes each one with its evidence, and the maestro only
   confirms it; while that memory is projected, the integrator reports each lesson in the cut's summary.
   `verify-part` and `codex-review` name these keys instead of the notes, through a proposal approved before the cut.

Criterion: `cargo test` of this workspace passes as a confined check on this machine, its host tests ignored in the cell
and counted by their reason, and every test, host tests included, passing in `verify-part`; `fabrewk config` shows both
profiles from the adopted policy; in a fixture, each detected value shown as detected, and a declared limit above the
detected one lowered to it; a private folder holding `host.notes` reported; this machine's folder converted, with no
`host.notes`, its data confirmed by the maestro in the chat with a signed move, and neither skill naming a note.

At 1h's cut, 0.3.0 is released and installed in this repository, as 0.2.0 was.

## Phase 2: the pilot, Fabrewk builds itself

Fabrewk dispatches its own work under this formula (alambique 6.48, 6.53; `bootstrap/plan.md` row 12).

1. The pilot's specification is an edit of this formula, approved before the phase starts: budget, hidden criteria,
   the six provoked refusals and the measures of both arms.
2. Tasks dispatched by Fabrewk, each built and reviewed by its profiles: the three defects of the stage already
   proposed (the import's entry block in the canonical documentation language; a clear refusal for a signing key
   protected by a passphrase; the evidence `ssh-keygen` never keeps), the import's remaining frictions, and
   `run <stage>` as section 5 of the specification states it (D-111 point 5).
   Among the import's frictions, the install line: the normal way to install Fabrewk becomes one short line that pipes
   the installer into `sh` and leads to the onboarding questions, `curl -fsSL https://<address>/install.sh | sh`,
   served from a stable address with no version in it and without curl's `--proto` and `--tlsv1.2` options. The
   README, the installation guides and the release notes give it first; reading the script before running it stays
   as the other way. The address is the maestro's decision before the task starts: a domain of the project's own, or,
   without one, the organization's GitHub Pages. Criterion: on a machine without Fabrewk, the documented line installs
   the release's binary after verifying its signature and checksum, and inside a Git repository with a terminal asks
   the onboarding questions.
3. Accepted as above; the external oracles hold for every accepted task: tests in a clean clone, the past-defect
   cases, Codex launched outside Fabrewk on the integrated commit, and the maestro's audit at each cut.
4. The pilot's report compares both arms by the same measures and names what is not comparable.

## Phase 3: production and the first outside project

If the pilot passes: production declared by the maestro and its release; TickBrew adopted as the first outside
project when its alambique, written by XEL, settles (`bootstrap/plan.md` row 13). If not: a diagnosis, corrections
and a new attempt with its own budget (6.48).

## Projected: Fabrewk on other platforms

Alambique 6.2 and 6.46 ask for Fabrewk on Linux, macOS and Windows, validated progressively, tested platforms told
apart from pending ones; Linux on ARM64 is the first. What follows is projected: this formula's approval authorizes none
of it, and each item becomes a phase or a subphase only by an edit of this formula, approved again, which also places it
before or after phases 2 and 3.

1. **The order.** Linux on x86_64 first, prepared on this machine and validated on a second host (a MacBook Pro 11,1
   running CachyOS), which also tests two hosts working on one project, each with its own private folder; then macOS,
   on this machine's other partition; then Windows, in a virtual machine on the second host.
2. **Linux on x86_64.** The cell's seccomp filter for x86_64, which also refuses the x32 and i386 interfaces; the musl
   release for `x86_64-unknown-linux-musl`; the installer and the release's packaging; the tests that assume aarch64.
   Validated on the second host: the cell, every suite, the machine's detection, and its private folder written for the
   first time.
3. **What each platform has, and an installer that receives any.** The repository keeps a manifest of each capability
   (the record and signing, the machine's detection, the confinement cell, each adapter, the release's binary) on each
   platform: validated (at which version), with code not yet validated, or not ported; a change of a dependency or of a
   capability puts a validated one back to be validated again. The installer refuses no platform: it installs the
   binary when there is one, offers to build from source when the code compiles, and in every case the agent reads the
   manifest and tells the maestro what works there, what is missing and what porting it would take. The agent
   diagnoses; the maestro decides whether and when a port is done. Without a cell, Fabrewk installs and serves what runs
   no one else (`status`, `config`, the record, signing, reading the domain) and runs no agent and no check, naming the
   port that is missing.
4. **An inventory of what depends on Unix,** made during the x86_64 port: each place the core depends on it (today 31
   uses in 14 files: file modes, symbolic links, a file's device, the SSH agent's socket, process groups and signals,
   and the cell), with what macOS and Windows need for each.
5. **macOS.** Its confinement decided first, a maestro's design decision (the system's sandbox or a virtual machine,
   6.46), as a crate beside `confine-bwrap`; the code that depends on Unix gathered in a platform module shared with
   Linux; the machine's detection from the system's own sources (memory from `sysctl hw.memsize`, the mounts and the
   file system from `statfs`, snapshots from APFS's); the binary, the installer, the private folder's and the tools'
   paths.
6. **Windows.** Its confinement as another crate beside `confine-bwrap` (AppContainer or a virtual machine); the platform
   module's Windows side (the SSH agent's named pipe, file permissions, processes); detection from
   `GlobalMemoryStatusEx`, `GetDiskFreeSpaceEx` and the volume shadow copies.
7. **Every design from now on** that depends on the platform says what is tied to which system and where that part
   lives, kept apart from what is common. Before 1h's cut, the machine's detection (1h point 3) is adjusted to it:
   Linux's readers kept apart, a value no reader of the system finds yet given as none with why, the file system that
   holds the repository detected on any system, and btrfs's figures given only on btrfs. The independent review's prompt asks the same of each
   change, through a proposal of `codex-review` approved by the maestro.
