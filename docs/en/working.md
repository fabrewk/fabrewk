# Working with Fabrewk

Fabrewk keeps a project's description, its decisions and the work of its agents in one folder of the repository,
`.brewstillery/`, and lets agents work only on what a person authorized, confined, with every decision signed. This
manual explains the parts and the cycle of work. Each command is described in full, with its options and refusals,
in the [command reference](../../crates/fabrewk/doc/reference.en.md).

## The parts, named after a distillery

- **Brewstillery**, the distillery, is Fabrewk's domain in the repository: the folder `.brewstillery/`. Everything
  Fabrewk writes lives there, but for a delimited block in `AGENTS.md` and `CLAUDE.md` and, when the folder is not
  published, one line in `.git/info/exclude`.
- **The alambique**, `.brewstillery/ALAMBIQUE.md`, describes what the project must be. Nobody edits it directly: its
  changes come from the fermentos, and only a maestro approves what enters it.
- **The formula**, `.brewstillery/FORMULA.md`, is the project's roadmap: the phases, subphases and cuts the
  integrator proposes from the alambique, which a maestro approves. A project has none until its integrator proposes
  one.
- **A fermento**, `.brewstillery/<alias>/fermento.md`, is each maintainer's own file, an extension of the chat, with
  what they want to add, remove or discuss, numbered or not. The maintainer writes under its heading
  `## Maestro [input]`; agents answer under its heading `## Agent [output]`, as the maintainer's language writes it
  (`## Agente [output]` in Spanish). Each heading stands alone and once outside code blocks, or the sweep stops without
  writing. The fermento never reaches a remote: the domain's ignore file leaves it out of every commit, and a clone
  gets an empty one at its first sweep. A fermento from before 0.3.0, with the lines `MAESTRO:` and `AGENT:` or the
  separator Fabrewk wrote then, is converted once by its first sweep, its input kept byte for byte; one a commit held
  leaves the tree in that sweep's commit, its file kept on disk.
- **The record**, under `.brewstillery/data/`, holds every event as an immutable file: proposals, authorizations,
  attempts, checks, reviews, acceptances. A person's event is signed with their SSH key. `STATUS.md` and `RULES.md`
  are views generated from it; never edit them.
- **The settings**: `.brewstillery/settings.toml` is the project's, in force only once a maestro adopts it;
  `.brewstillery/<alias>/settings.toml` holds a maintainer's preferences, which never widen any permission.
- **The local area**, `.brewstillery/local/`, is never versioned: evidence, caches, temporary copies and the lock.
- **The private folder**, `~/.config/fabrewk/`, is outside every repository and hidden from every agent.

## Who does what

- A **maestro** makes the decisions: adopts the settings, authorizes and accepts work, approves the alambique. Each
  of these moves takes the maestro's own words (`--say`), recorded as written and signed with their key.
- A **contributor** proposes, and grants nothing.
- An **agent** works only inside a confined copy, on a task a maestro authorized or that the approved formula lets
  the integrator authorize (see "Inside the approved formula"). It carries a person's move with the person's words
  and never signs it (see "Moves from the chat"). An extension carries none, and an installation runs in the person's
  own terminal (`AGENT_ENVIRONMENT`): a cooperative check, since a process can clear its environment; the signature is
  what binds the move to the maestro.

A person's move given without its words on a terminal asks for them; `authorize` and `accept` without `--seen` show
first what they bind, as `status` shows it. With no terminal, the words and the digest are given as options.

Words copied from an example that help prints are refused (`WORDS_COPIED`). A move that changes what agents may do
names each widening it makes with `--widen <key>`.

## The settings

The installation writes the first `settings.toml` with the maestro, the languages and the tools chosen. It declares
no model and no profile: before any run, a maestro adds them (the models a tool may use and the profiles that join a
tool, a model and an effort for building and for reviewing), then adopts the file:

    fabrewk config          # the effective settings, with their source, and what is not adopted yet
    fabrewk adopt --say '<your words>'

`fabrewk config` also shows what this machine has: the tools found, the confinement and every control, each marked
as effective or cooperative.

A machine's own data goes in `machine.toml`, in its private folder, and only what Fabrewk cannot detect: under `[host]`,
the `scope` command that wraps a heavy run (`{memoryMegabytes}` in it stands for that run's memory), the `environment` a
build runs with (no variable names a token, a secret, a password, a key or a credential: `config` shows them), and
`reads`, where a folder a check reads lies on this machine (`<folder>=<path>`, for a folder the project file's
`checks.<name>.reads` names); each routine that frees disk as `[host.cleanup.<name>]`, its `command` and who runs it
(`by`: `agent`, or `maestro` alone); and each kind of heavy run's limits as `[host.runs.<kind>]` (`suite`, `build`,
`mutation` or `review`): `memoryMegabytes`, `jobs`, `parallel` (how many of its kind run at once), `minutes`,
`testSeconds`, `buildSeconds` and `processMegabytes`. Fabrewk detects the rest (the memory, total and available; the
cores; the free space where the repository and the temporary folder live; the file system that holds the repository;
whether the temporary folder is held in memory; whether a snapshot configuration covers the repository's subvolume;
and, on btrfs, its unallocated space and the space free inside its data and metadata; on a system Fabrewk has no reader
for yet, each of these it cannot read is none, saying so) and derives each heavy run's limits from it: half the memory, the cores, and as many at
once as that half holds; a declared limit only lowers them. None of it grants anything. No one writes that folder by
hand: the integrator proposes the machine's data, a maestro confirms it in the chat, and `fabrewk machine` writes it
with their signed confirmation; `check` reports a file no maestro confirmed as it stands, and one that still holds the
retired `notes`. No agent reads that folder: `config`, `check` and `status` show what is detected, with how and when,
and each heavy run's limits, and the project's skills name the keys, never the figures.

## The cycle of the alambique

1. A maintainer writes their ideas in their fermento, under the heading `## Maestro [input]`, numbered or not, and
   need not commit them.
2. The integrator, an agent, reads them and records its answer with `fabrewk sweep <alias> --answer <file>`: each idea
   it answers, given as a passage of the maintainer's text, in the order it chooses, what it recommends and, where
   there is consensus, the text it drafts. The record keeps each idea's digest, never its text. The answer is written
   under the heading `## Agent [output]`, in prose, and holds only that: each drafted edit is a pending proposal, shown
   with what it changes and what approving it does. The skills the tools load from outside the project are shown by
   `fabrewk check` and `fabrewk status` instead.
3. A maestro reads the proposal in `fabrewk status` and approves it, `fabrewk approve <proposal> --say '<words>'`,
   which applies the edit and commits the alambique alone, or discards it, `fabrewk discard <proposal> --say
   '<words>'`. A proposal goes stale when the alambique, the rules or the formula it edits change; whether its idea
   still stands in the fermento does not matter. The integrator withdraws one that no longer applies in its answer.
   At every sweep, the answer tells the maintainer each idea a maestro decided a proposal of, with none left pending,
   so that they delete it from their input while it stands.
4. An alambique edited by hand is not approved until a maestro approves it as it stands: `fabrewk approve alambique
   --say '<words>'`. While it is not approved, no run starts and no task is accepted (`ALAMBIQUE_UNAPPROVED`).

## The formula

1. The integrator writes the formula in `FORMULA.md`, or drafts an edit of it in a fermento's answer, as for the
   alambique (target `formula`, whose one unit is its whole text).
2. A maestro approves it with one signed move: `fabrewk approve formula --say '<words>'` for the file as it stands,
   or `fabrewk approve <proposal> --say '<words>'` for a drafted edit; either commits the formula alone. The record
   keeps each approved version by its digest.
3. A formula approved before Fabrewk could record it, by the maestro's signed commit of `FORMULA.md` alone, is
   imported as its first approval with `fabrewk import <commit>`, which takes no words and makes no new signature:
   Git verifies the commit's signature against a maestro's key in the policy in force.
4. While `FORMULA.md` differs from its last approval, no run starts, no task is accepted and no stage closes
   (`FORMULA_UNAPPROVED`); `fabrewk check` reports it.
5. The integrator records the cut it works on, `fabrewk cut <cut>` (its heading's identifier, as `1a`), and reports
   it done for the maestro's audit with `fabrewk cut <cut> --report`; the maestro audits it in the chat or in their
   fermento, and the agent records their verdict with their words: `fabrewk audit <cut> --verdict accept`, `reject`
   or `changes`, with `--say`. A cut opens only once the previous one is accepted; one rejected, or with changes asked
   for, is opened again, corrected and reported. `fabrewk status` and `STATUS.md` show the formula's approval, the
   last cut and where it stands, and the audit that waits, and name `FORMULA.md` as what an agent reads next.

## Inside the approved formula

1. Each phase of the formula may declare its bounds under its heading: a line `Bounds:`, then one item per bound,
   its values separated by commas; `tokens` may be left out, and a phase that declares none lets an agent do nothing.
   Profiles and checks are named as the project file declares them:

       Bounds:

       - paths: `src/**`, `docs/**`
       - dispatches: 40
       - minutes: 600
       - tokens: 2000000
       - providers: anthropic, openai
       - build: build
       - review: review
       - checks: test

2. While a cut is in progress, the integrator, inside its agent, authorizes, runs, accepts, rejects and closes the
   stages and tasks of its work with the same commands and no `--say`: the record names the agent as the actor, and
   each move cites the formula's approval and the cut. It accepts a task only once it is verified: its required
   checks passed and an independent review accepted the same candidate; the integration follows in the same command.
3. A move beyond the bounds of the cut's phase is refused with `BOUND_EXCEEDED`, which names the bound: a file
   outside its paths, a profile, provider or check that is not its own, a stage that defines its own checks, a budget
   that, with the stages agents authorized in the phase, passes the phase's, a task halted with no progress, or no cut
   in progress. The move waits for an approved edit of the formula, or for a maestro's own move.
4. A person's moves that remain are approving the alambique and the formula, adopting the settings, discarding a
   proposal, auditing a cut, and the extraordinary authorizations: a widening (`--widen`, a maestro's alone) and a
   release.

## Moves from the chat

1. A maestro makes every move of theirs in the chat or in their fermento, in their own words. The agent carries it
   to Fabrewk with those words as given (`--say`), without asking for a command or a terminal; the record names the
   maestro as the actor and the agent as its carrier.
2. Inside an agent, only the SSH agent signs the move (`ssh-keygen -Y sign -U`), with the key Git signs with: Fabrewk
   opens no key file, and never asks for, reads or passes a passphrase. Git's `user.signingkey` names the public key
   file, whose name (or its link's target's) ends in `.pub`, or the private key file, whose public key Fabrewk reads
   beside it without ever opening the private one; of a file that may hold the public key, Fabrewk reads it one byte
   at a time and stops at the first that cannot begin a public key, so that of a private key only its first byte is
   read. A `key::` literal is signed by the SSH agent alone, in the terminal too. The maestro confirms each use of the key
   outside the chat and the terminal: the SSH agent asks in a window of their system, or a hardware key asks for a
   touch. A move the SSH agent does not sign is refused with nothing written (`SIGNATURE_UNCONFIRMED`): no SSH agent
   is reachable, it does not hold the key, or the use was denied.
3. Fabrewk knows the move is legitimate by its signature, verified against the maestro's key in the policy in force:
   the words are the decision, the signature is who made it.
4. Set up once: an SSH agent that asks through a confirmation program (`SSH_ASKPASS`), `SSH_AUTH_SOCK` naming it in
   the environment the agents' tools start from, and the key added with a confirmation on each use (`ssh-add -c`).
5. The limits, as they are. No protocol shows whether the SSH agent holds the key with a confirmation, so Fabrewk
   cannot see it: a key held without one signs without asking. The window names the key, not what is signed, so
   confirm only a move you just asked for. A process of the same user can change the SSH agent's settings; a hardware
   key's touch it cannot.
6. What the maestro asks for in the chat, to settle a controversy or get a result at once, does not go through the
   fermento: the integrator records the proposal with `fabrewk propose <file>`, the file holding the maestro's alias,
   their words as said, which the record keeps with the proposal, and the drafted edit; no fermento is read or
   written. The maestro approves or discards it in the chat with the same signed move.

## The cycle of a task

1. **Propose.** Anyone writes a stage and its tasks as a JSON file and records it with `fabrewk propose <file>`. A
   task names its goal, its requirements with their criteria, the files it may change, its checks, its build and
   review profiles and its limits; no task may reach `.git` or `.brewstillery/` (`PROTECTED_PATH`). Proposing grants
   nothing. `fabrewk propose --help` prints the file's format.
2. **Authorize.** A maestro reads the task or the stage in `fabrewk status <id>`, which prints a digest of what was
   shown, and authorizes it: `fabrewk authorize <id> --seen <digest> --say '<words>'`. If the subject changed since it
   was read, the move is refused (`TASK_CHANGED`). With `--run`, the run starts in the same command.
3. **Run.** `fabrewk run <id> --say '<words>'` runs rounds: the builder agent works in a confined copy of the base
   tree, without the repository's `.git`, with no access to the private folder and only the network its provider
   needs; Fabrewk records its candidate, runs the checks, and dispatches the reviewer on the same candidate. The run
   ends with a verified task, or halts and waits for a person (exit status 4), naming why. `run <stage>` runs the
   stage's first task that may start a run.
4. **Accept or reject.** A maestro reads the verified candidate in `fabrewk status <task>` and accepts it, `fabrewk
   accept <task> --seen <digest> --say '<words>'`, which integrates it into the branch in the same command, or
   rejects it, `fabrewk reject <task> --say '<words>'`.
5. **Close.** When every task of a stage has ended, every fermento was swept after the last of them, the alambique
   is as last approved and the record is committed, a maestro closes the stage: `fabrewk close <stage> --say
   '<words>'`.

A task that changes a path it may not change, or that leaves a suspected credential in its candidate, is halted
(`LANE_VIOLATION`, `CREDENTIAL_SUSPECTED`). A run killed part-way is halted by the next command that writes.

## Checking the repository

- `fabrewk status` shows the record's health, the policy in force and the state of each stage and task.
- `fabrewk check` verifies the settings, the policy, the record, the domain, the credentials and the private folder;
  it exits 3 when it finds an error; warnings alone, such as settings not adopted yet, exit 0.

`.brewstillery/bootstrap/` records Fabrewk's own construction by hand. It exists only in Fabrewk's own repository,
never in a project Fabrewk serves. C13 verifies: "After the import, bootstrap/ contains exactly the imported files,
byte for byte, with no links or empty directories." Differences are reported as `BOOTSTRAP_CHANGED`.

Every built-in command but `onboard` takes `--json`, which prints one document with a `schema` field, for agents and
scripts. The reading commands, `status`, `config`, `check` and `assess`, also take `--compact`, the agents' shorter form: the
schema on the first line, then a line per entry, its tag and its fields in a fixed order separated by tabs, as the
command reference lists them. Every built-in command takes `--help`, which prints text. [The commands](commands.md) lists them all.

## The project's global extensions

A global extension is something an agent tool loads besides its model, adopted by the project for every machine that
clones it: a skill, an MCP server, a plugin, a hook, a direct installation. Each is pinned to the version a maestro
approved and holds no credential and nothing of a machine.

- A skill lives in `.brewstillery/skills/<name>/`, its `SKILL.md` first. `fabrewk check` reports one no maestro
  approved, one changed since its approval, and one approved and gone (`SKILL_CHANGED`); no one edits a skill by hand.
- Every other one is a table `[globals.<name>]` of the project file: its `kind` (`mcp`, `plugin`, `hook`, `install` or
  `other`), its `source`, the `version` approved and the `tools` that load it; the `command` the tool runs, the `url`
  it reaches, or a hook's `event` and `matcher`, when its kind has them; and in `needs`, by name only, what a machine
  needs for it: a name in capitals is an environment variable, any other a program. A value with a home's path or the
  shape of a token, or a URL's user and password, is refused, already at the proposal. Each machine sets what an
  extension needs in the tool's own store, its environment, or as a file of its name in its private folder's `needs/`,
  which Fabrewk never opens;
  `fabrewk check` warns of each one this machine lacks (`NEED_MISSING`, C14), looking only at whether it is there,
  never showing a value.

The integrator proposes each one with its permissions, provenance, version and effects, and the fermento's answer shows
them. A maestro approves it with one signed move, in the chat or the fermento: the skill's files are written, or the
declaration is put in the project file, which the same move adopts, each in a commit of its own. A plain `fabrewk
adopt` never brings a global extension into force: it refuses a change to a `[globals.<name>]` table.

From what is approved, Fabrewk writes the files each tool loads them from, so that a clone loads them with nothing set
up by hand: each skill in `.claude/skills/` for Claude Code and `.agents/skills/` for Codex; the MCP servers in
`.mcp.json` and `.codex/config.toml`; the hooks in `.claude/settings.json` and `.codex/hooks.json`. Every command that
writes writes them again, never over a file that is not the one it wrote; in the published mode the record commit
takes them, in the others the product's own commit does. `fabrewk check` reports one missing, changed by hand or not
Fabrewk's (`TOOL_FILE_CHANGED`), and `fabrewk config` lists them with each extension a tool cannot load and why. Each
tool still asks what it asks on its own: Claude Code, to approve the project's MCP servers; Codex, to trust the
project before it reads `.codex/`, and to review each hook. Fabrewk confirms none of it for anyone.

A machine may have extensions of its own, which never travel with the project: what each tool loads from its user's
folders (skills, MCP servers, hooks, plugins, subagents). `fabrewk check`, `status` and `config` show them by name and
never touch them; they warn about one that bears the name of a global extension, and about a setting of the machine
that skips a tool's permissions, which a personal setting never does to the project (base rule 6).

The integrator of a phase writes the subagents it needs in its tool's own folder (`.claude/agents/` for Claude Code),
with no signature, and retires them once the cut is accepted. Their frame is a global extension of kind `subagents`,
which a maestro approves as any other: the tools it names in `tools`, and what each subagent may hold, the tools in
`allow`, the models in `models`, the permission modes in `modes`, and how many run at once in `parallel`; the
formula's bounds of the phase hold their paths and budget. `fabrewk check` reports each one beyond its frame
(`SUBAGENT_OUTSIDE`, C15): a field the adapter does not know, servers or hooks of its own, a skill not approved, the
mode that skips every confirmation, or a tool, model or mode the frame leaves out. A cut is not reported while one
stands beyond it, its report keeps each one's digest, and no cut opens while one stands. A subagent that proved its
worth across phases can be proposed as a permanent one: a maestro approves it as a skill, one file
`.brewstillery/agents/<name>/AGENT.md`, and Fabrewk writes it where its tool loads it (`.claude/agents/<name>.md`); it
is no phase's, so no frame holds it and no cut waits for it.

## Extensions

A program named `fabrewk-<name>` runs as `fabrewk <name>` when `[extensions.<name>]` in the settings permits it. It
runs confined, writes nothing in the repository itself, and prints only requests (a note, or a task proposal, which
grants nothing), which the core applies after it exits successfully. `fabrewk config` lists each extension with its
path and digest.
