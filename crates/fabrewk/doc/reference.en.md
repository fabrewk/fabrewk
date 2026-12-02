# fabrewk: command reference

Generated from the declaration of commands; it lists exactly the commands that exist.

## `fabrewk status [<id>] [--json] [--compact]`

Shows the record's health, the policy in force and the state of each stage and task.

- `<id>`: A stage or a task, by its identifier (s-… or t-…): shows it with its events.
- `--json`: Gives the output as one JSON document with a schema field.
- `--compact`: Gives the output in the compact form for agents: the document's schema, then a line for each entry, its tag and its fields separated by tabs, as the reference lists them.
- `--help`: Shows this help.

Moves it may cause: none.

Documents with --json: `fabrewk.status/7`, `fabrewk.subject/4`

Compact form (--compact), each line's tag and fields; a field written as a dot is the entry itself, and a field through * a list:

- `fabrewk.status/7` `record`: record mode
- `fabrewk.status/7` `problem`: code path detail run
- `fabrewk.status/7` `policy`: digest pending
- `fabrewk.status/7` `formula`: approved unapproved
- `fabrewk.status/7` `cut`: id reported at audit/verdict
- `fabrewk.status/7` `stage`: id state tasks/*/id
- `fabrewk.status/7` `task`: id state
- `fabrewk.status/7` `waiting`: who what id since
- `fabrewk.status/7` `local`: evidence tmp
- `fabrewk.status/7` `skills`: tool listed names/* shadows/*
- `fabrewk.status/7` `detected`: name value how at why
- `fabrewk.status/7` `limit`: kind name value source detected declared
- `fabrewk.status/7` `next`: .
- `fabrewk.subject/4` `subject`: id subject state stage lang allowed/*
- `fabrewk.subject/4` `goal`: goal
- `fabrewk.subject/4` `event`: seq kind actor at
- `fabrewk.subject/4` `shown`: digest
- `fabrewk.subject/4` `accepting`: digest
- `fabrewk.subject/4` `halt`: code reason
- `fabrewk.subject/4` `next`: .

## `fabrewk config [<key>] [--json] [--compact]`

Shows every effective setting with its source, the changes not adopted, the keys, what this machine has and every control.

- `<key>`: One setting, by its key path: shows only its value and source.
- `--json`: Gives the output as one JSON document with a schema field.
- `--compact`: Gives the output in the compact form for agents: the document's schema, then a line for each entry, its tag and its fields separated by tabs, as the reference lists them.
- `--help`: Shows this help.

Moves it may cause: none.

Documents with --json: `fabrewk.config/6`, `fabrewk.value/1`

Compact form (--compact), each line's tag and fields; a field written as a dot is the entry itself, and a field through * a list:

- `fabrewk.config/6` `config`: policy person backend tools/*
- `fabrewk.config/6` `value`: key source from value
- `fabrewk.config/6` `pending`: key effect place
- `fabrewk.config/6` `key`: alias kind touch
- `fabrewk.config/6` `machine`: space name present how version path
- `fabrewk.config/6` `extension`: name path digest
- `fabrewk.config/6` `control`: subject at guard control
- `fabrewk.config/6` `residual`: from risk
- `fabrewk.config/6` `detected`: name value how at why
- `fabrewk.config/6` `limit`: kind name value source detected declared
- `fabrewk.value/1` `value`: key source from value

Refusals

- `POLICY_ABSENT`: No policy is adopted, so there is no effective configuration and no maintainer.
- `SETTINGS_INVALID`: A settings file does not read or validate.
- `SETTINGS_KEY_NOT_PERSONAL`: A personal file holds a key that only the project file may set.
- `ALIAS_MISMATCH`: The personal file names another maintainer than its directory.
- `PRIVATE_FOLDER_PERMISSIONS`: The private folder gives access to someone other than its owner, so Fabrewk does not read it.
- `KEY_UNKNOWN`: No setting is declared at this key path.

## `fabrewk check [--json] [--compact]`

Verifies the settings, the policy, the record, the domain, the credentials and the private folder.

- `--json`: Gives the output as one JSON document with a schema field.
- `--compact`: Gives the output in the compact form for agents: the document's schema, then a line for each entry, its tag and its fields separated by tabs, as the reference lists them.
- `--help`: Shows this help.

Moves it may cause: none.

Documents with --json: `fabrewk.check/4`

Compact form (--compact), each line's tag and fields; a field written as a dot is the entry itself, and a field through * a list:

- `fabrewk.check/4` `check`: errors warnings
- `fabrewk.check/4` `finding`: check severity code path detail run
- `fabrewk.check/4` `skills`: tool listed names/* shadows/*
- `fabrewk.check/4` `detected`: name value how at why
- `fabrewk.check/4` `limit`: kind name value source detected declared

| | Verifies | Codes | Control |
| --- | --- | --- | --- |
| C1 | The settings files read and validate, and each maintainer's file holds only personal keys. | `SETTINGS_INVALID`, `SETTINGS_KEY_NOT_PERSONAL`, `ALIAS_MISMATCH` | effective |
| C2 | A policy is adopted, and the project file equals it or its change is pending. | `POLICY_ABSENT`, `POLICY_PENDING`, `INSTALLATION_INCOMPLETE` | effective |
| C3 | The record replays: versions, digests, canonical form, chains, forks, transitions, signatures, identifiers. | `RECORD_VERSION_UNKNOWN`, `RECORD_BROKEN`, `RECORD_DIGEST_MISMATCH`, `RECORD_NONCANONICAL`, `RECORD_FORK`, `RECORD_TRANSITION_INVALID`, `ATTEMPT_ENDED`, `RECORD_SIGNATURE_INVALID`, `RECORD_ID_COLLISION` | effective |
| C4 | The record is present and has not rolled back: effective where Git's history is walked, cooperative on one machine. | `RECORD_ABSENT`, `RECORD_ROLLBACK`, `MARK_INVALID` | effective |
| C5 | STATUS.md and RULES.md are what a fresh generation from the record gives. | `VIEW_STALE` | effective |
| C6 | Each fermento has its Maestro heading and then its Agent heading, each once outside fenced code blocks; or, until its first sweep, the lines or the separator Fabrewk wrote before them. | `SEPARATOR_MISSING`, `SEPARATOR_AMBIGUOUS`, `SEPARATOR_DAMAGED` | effective |
| C7 | The alambique and the formula are the texts a maestro last approved, each skill the version a maestro approved, and the tools' files those Fabrewk writes from them. | `ALAMBIQUE_UNAPPROVED`, `FORMULA_UNAPPROVED`, `SKILL_CHANGED`, `TOOL_FILE_CHANGED` | effective |
| C8 | The domain's entries, the aliases, its ignore file, and the product's ignore rule. | `DOMAIN_UNKNOWN_ENTRY`, `ALIAS_INVALID`, `GITIGNORE_CHANGED`, `DOMAIN_NOT_IGNORED` | effective |
| C9 | No file looks like a credential: a heuristic. | `CREDENTIAL_SUSPECTED` | cooperative |
| C10 | The record's files are committed where the publication mode commits them. | `RECORD_UNCOMMITTED` | effective |
| C11 | The private folder gives access to its owner only. | `PRIVATE_FOLDER_PERMISSIONS` | effective |
| C12 | Every maintainer directory is listed in the policy, and its fermento, if it has one, is a regular file. | `MAINTAINER_UNLISTED`, `FERMENTO_MISSING` | effective |
| C13 | After the import, bootstrap/ contains exactly the imported files, byte for byte, with no links or empty directories. | `BOOTSTRAP_CHANGED` | effective |
| C14 | What the global extensions need on this machine is there, by name: an environment variable set, or a program in PATH; no value is read out or shown. | `NEED_MISSING` | cooperative |
| C15 | Each phase subagent stands inside its frame: no field the adapter does not know, no extension or mode beyond it, its tools, model and mode among those the frame allows. | `SUBAGENT_OUTSIDE` | effective |
| C16 | The machine's file holds no retired key, and it is the one a maestro last confirmed, as Fabrewk wrote it. | `MACHINE_KEY_RETIRED`, `MACHINE_UNCONFIRMED` | cooperative |

## `fabrewk assess [--mode <mode>] [--publication <mode>] [--alias <alias>] [--key <file>] [--tool <name>]… [--lang <tag>] [--purpose <text>] [--audience <text>] [--excluded <text>] [--json] [--compact]`

Assesses this repository, writing nothing: the verdict with its reasons, and the plan of what Fabrewk would write, with its digest.

- `--mode <mode>`: adopt, for Fabrewk to administer the repository, or review, to only review it; by default, adopt.
- `--publication <mode>`: Whether the maintainers publish .brewstillery/: published (with the product), own-repository (a repository of its own) or unpublished.
- `--alias <alias>`: The first maestro's alias: lowercase letters and digits, words joined by a hyphen.
- `--key <file>`: The file that holds the first maestro's one OpenSSH public key, the one Git signs with.
- `--tool <name>`: A built-in tool to declare, by name; give it once for each.
- `--lang <tag>`: The project's canonical documentation language and the first maestro's language, as a language tag; by default, en.
- `--purpose <text>`: The first alambique's answer: what the project must achieve, written as given.
- `--audience <text>`: The first alambique's answer: for whom the project is, written as given.
- `--excluded <text>`: The first alambique's answer: what the project leaves out, written as given.
- `--json`: Gives the output as one JSON document with a schema field.
- `--compact`: Gives the output in the compact form for agents: the document's schema, then a line for each entry, its tag and its fields separated by tabs, as the reference lists them.
- `--help`: Shows this help.

Moves it may cause: none.

Documents with --json: `fabrewk.assessment/1`

Compact form (--compact), each line's tag and fields; a field written as a dot is the entry itself, and a field through * a list:

- `fabrewk.assessment/1` `assessment`: digest plan/verdict plan/incomplete/*
- `fabrewk.assessment/1` `reason`: reason blocks path detail
- `fabrewk.assessment/1` `effect`: kind file key count
- `fabrewk.assessment/1` `file`: path action
- `fabrewk.assessment/1` `warning`: title
- `fabrewk.assessment/1` `next`: shell command text
- `fabrewk.assessment/1` `apply`: shell command

Refusals

- `NOT_A_REPOSITORY`: This is not the root of the repository's main working tree.
- `ALIAS_INVALID`: A name that is not a valid alias: lowercase letters, digits and single hyphens, starting with a letter, at most 32 characters, and not a reserved name.
- `PRIVATE_FOLDER_INCLUDED`: Git's configuration names a file of Fabrewk's private folder, an include or its attributes file, which Git would open: assess stops before running any other Git.
- `TOOL_FAILED`: An external tool failed; what it printed is kept as evidence, never shown here.
- `TOOL_MISSING`: A tool this needs is not on this machine.

## `fabrewk apply <plan> [--mode <mode>] --publication <mode> --alias <alias> --key <file> [--tool <name>]… [--lang <tag>] [--purpose <text>] [--audience <text>] [--excluded <text>] --say <words> [--say-lang <tag>] [--json]`

A maestro applies the plan assess printed, with the same options and their own words.

- `<plan>`: The digest of the plan assess printed.
- `--mode <mode>`: adopt, for Fabrewk to administer the repository, or review, to only review it; by default, adopt.
- `--publication <mode>`: Whether the maintainers publish .brewstillery/: published (with the product), own-repository (a repository of its own) or unpublished.
- `--alias <alias>`: The first maestro's alias: lowercase letters and digits, words joined by a hyphen.
- `--key <file>`: The file that holds the first maestro's one OpenSSH public key, the one Git signs with.
- `--tool <name>`: A built-in tool to declare, by name; give it once for each.
- `--lang <tag>`: The project's canonical documentation language and the first maestro's language, as a language tag; by default, en.
- `--purpose <text>`: The first alambique's answer: what the project must achieve, written as given.
- `--audience <text>`: The first alambique's answer: for whom the project is, written as given.
- `--excluded <text>`: The first alambique's answer: what the project leaves out, written as given.
- `--say <words>`: Your own words for this decision, kept verbatim and signed. Words copied from an example, such as “I agree.”, are refused. Left out on a terminal, they are asked. An agent gives them only to carry a person's move: the words that person said in the chat or the fermento, as given; the SSH agent then signs it, once the person confirms the use of their key.
- `--say-lang <tag>`: The language tag of your words; by default, your languages.agentInteraction.
- `--json`: Gives the output as one JSON document with a schema field.
- `--help`: Shows this help.

Your words: They say why you bring Fabrewk into this repository as the plan shows it. The record keeps them verbatim, signed with your key, with the installation and the first adoption of the policy: your first decision in the project.

Moves it may cause: `assessed` (repository assessed), `publication-decided` (publication decided), `policy-adopted` (policy adopted), `alambique-baseline` (alambique's baseline), `installed` (installed).

Documents with --json: `fabrewk.applied/1`

Refusals

- `AGENT_ENVIRONMENT`: This runs inside an extension, which never carries a person's move, or inside an agent for an installation, which the person makes in their own terminal; their markers are in the environment. The check is cooperative: a process can clear its environment.
- `PLAN_CHANGED`: The plan assess gives now, with these options, is not the one named, or a file the plan writes changed since: applying it would write over what you did not see.
- `VERDICT_NONE`: The plan's verdict is none: a reason it gives blocks it.
- `MODE_NOT_AVAILABLE`: Review mode is not built yet, so a plan for it cannot be applied.
- `ROLE_FORBIDDEN`: The key signing this move, or the maintainer a proposal from the chat names, holds no role in the policy that may make it.
- `WORDS_MISSING`: A person's move needs your own words, given with --say: not empty, and valid UTF-8 text.
- `WORDS_COPIED`: The words given are the example that help prints, not your own.
- `ALIAS_INVALID`: A name that is not a valid alias: lowercase letters, digits and single hyphens, starting with a letter, at most 32 characters, and not a reserved name.
- `PRIVATE_FOLDER_INCLUDED`: Git's configuration names a file of Fabrewk's private folder, an include or its attributes file, which Git would open: assess stops before running any other Git.
- `DOMAIN_NOT_IGNORED`: The product's repository does not ignore .brewstillery/, so a commit there would publish it.
- `RECORD_ABSENT`: There is no record here.
- `INSTALLATION_INCOMPLETE`: An apply began here and did not finish, so no other command may write until it does.
- `POLICY_ABSENT`: No policy is adopted, so there is no effective configuration and no maintainer.
- `RECORD_BROKEN`: The record is broken: its files are not one unbroken chain.
- `RECORD_DIGEST_MISMATCH`: An event file's content is not the one its name records.
- `RECORD_NONCANONICAL`: An event file is not in canonical form, so its digest cannot be trusted.
- `RECORD_FORK`: Two events stand at the same place of one stream: two clones wrote there.
- `RECORD_TRANSITION_INVALID`: An event stands where the transition table does not allow it.
- `ATTEMPT_ENDED`: The record ends an attempt that is not open.
- `RECORD_SIGNATURE_INVALID`: A person's event is not signed by the key and role the policy gives its signer.
- `RECORD_VERSION_UNKNOWN`: An event is not of a schema this version of Fabrewk knows.
- `RECORD_ID_COLLISION`: Two stages or two tasks were given the same identifier.
- `RECORD_ROLLBACK`: The record lost events it held before: a rollback.
- `MARK_INVALID`: This machine's mark of the record (local/cache/heads.json) is damaged or names an event the record does not hold there.
- `CHECK_UNKNOWN`: A verification could not run, so its result is unknown, and an unknown result is never a pass.
- `NOT_A_REPOSITORY`: This is not the root of the repository's main working tree.
- `HEAD_DETACHED`: Git's head names no branch, so there is no record branch.
- `PRIVATE_FOLDER_PERMISSIONS`: The private folder gives access to someone other than its owner, so Fabrewk does not read it.
- `SETTINGS_INVALID`: A settings file does not read or validate.
- `LOCK_HELD`: Another Fabrewk command holds the lock of this repository's record, or another task is running: one writer and one run at a time.
- `RECORD_HEAD_MOVED`: Something wrote in the record without its lock while this command ran; this command wrote nothing.
- `RECORD_COMMIT_RACE`: The branch moved while Fabrewk committed the record; its events are written but not committed.
- `TOOL_FAILED`: An external tool failed; what it printed is kept as evidence, never shown here.
- `TOOL_MISSING`: A tool this needs is not on this machine.

## `fabrewk onboard`

Asks the installation's questions on the terminal, shows the plan, and applies it on the person's explicit yes and their own words; inside an agent, it prints what the agent follows to onboard the repository instead.

- `--help`: Shows this help.

Your words: The words the interview asks after your yes say why you bring Fabrewk into this repository as the plan shows it. The record keeps them verbatim, signed with your key, with the installation and the first adoption of the policy, as apply does.

Moves it may cause: `assessed` (repository assessed), `publication-decided` (publication decided), `policy-adopted` (policy adopted), `alambique-baseline` (alambique's baseline), `installed` (installed).

Refusals

- `TERMINAL_REQUIRED`: There is no terminal to ask the questions on, so onboard asks nothing and writes nothing.
- `NOT_A_REPOSITORY`: This is not the root of the repository's main working tree.
- `ALIAS_INVALID`: A name that is not a valid alias: lowercase letters, digits and single hyphens, starting with a letter, at most 32 characters, and not a reserved name.
- `PRIVATE_FOLDER_INCLUDED`: Git's configuration names a file of Fabrewk's private folder, an include or its attributes file, which Git would open: assess stops before running any other Git.
- `PLAN_CHANGED`: The plan assess gives now, with these options, is not the one named, or a file the plan writes changed since: applying it would write over what you did not see.
- `ROLE_FORBIDDEN`: The key signing this move, or the maintainer a proposal from the chat names, holds no role in the policy that may make it.
- `WORDS_COPIED`: The words given are the example that help prints, not your own.
- `DOMAIN_NOT_IGNORED`: The product's repository does not ignore .brewstillery/, so a commit there would publish it.
- `RECORD_ABSENT`: There is no record here.
- `INSTALLATION_INCOMPLETE`: An apply began here and did not finish, so no other command may write until it does.
- `POLICY_ABSENT`: No policy is adopted, so there is no effective configuration and no maintainer.
- `RECORD_BROKEN`: The record is broken: its files are not one unbroken chain.
- `RECORD_DIGEST_MISMATCH`: An event file's content is not the one its name records.
- `RECORD_NONCANONICAL`: An event file is not in canonical form, so its digest cannot be trusted.
- `RECORD_FORK`: Two events stand at the same place of one stream: two clones wrote there.
- `RECORD_TRANSITION_INVALID`: An event stands where the transition table does not allow it.
- `ATTEMPT_ENDED`: The record ends an attempt that is not open.
- `RECORD_SIGNATURE_INVALID`: A person's event is not signed by the key and role the policy gives its signer.
- `RECORD_VERSION_UNKNOWN`: An event is not of a schema this version of Fabrewk knows.
- `RECORD_ID_COLLISION`: Two stages or two tasks were given the same identifier.
- `RECORD_ROLLBACK`: The record lost events it held before: a rollback.
- `MARK_INVALID`: This machine's mark of the record (local/cache/heads.json) is damaged or names an event the record does not hold there.
- `CHECK_UNKNOWN`: A verification could not run, so its result is unknown, and an unknown result is never a pass.
- `HEAD_DETACHED`: Git's head names no branch, so there is no record branch.
- `PRIVATE_FOLDER_PERMISSIONS`: The private folder gives access to someone other than its owner, so Fabrewk does not read it.
- `SETTINGS_INVALID`: A settings file does not read or validate.
- `LOCK_HELD`: Another Fabrewk command holds the lock of this repository's record, or another task is running: one writer and one run at a time.
- `RECORD_HEAD_MOVED`: Something wrote in the record without its lock while this command ran; this command wrote nothing.
- `RECORD_COMMIT_RACE`: The branch moved while Fabrewk committed the record; its events are written but not committed.
- `TOOL_FAILED`: An external tool failed; what it printed is kept as evidence, never shown here.
- `TOOL_MISSING`: A tool this needs is not on this machine.

## `fabrewk adopt --say <words> [--say-lang <tag>] [--widen <key>]… [--json]`

A maestro adopts the project file as the policy in force, naming every widening it makes.

- `--say <words>`: Your own words for this decision, kept verbatim and signed. Words copied from an example, such as “I agree.”, are refused. Left out on a terminal, they are asked. An agent gives them only to carry a person's move: the words that person said in the chat or the fermento, as given; the SSH agent then signs it, once the person confirms the use of their key.
- `--say-lang <tag>`: The language tag of your words; by default, your languages.agentInteraction.
- `--widen <key>`: Names a widening of authority this move makes, by its key path; give it once for each.
- `--json`: Gives the output as one JSON document with a schema field.
- `--help`: Shows this help.

Your words: They say why you adopt the project file as the policy in force, and why each widening you name. The record keeps them verbatim, signed with your key, with the adoption; every later command reads the policy you adopted.

Moves it may cause: `policy-adopted` (policy adopted).

Documents with --json: `fabrewk.adopted/2`

Refusals

- `AGENT_ENVIRONMENT`: This runs inside an extension, which never carries a person's move, or inside an agent for an installation, which the person makes in their own terminal; their markers are in the environment. The check is cooperative: a process can clear its environment.
- `ROLE_FORBIDDEN`: The key signing this move, or the maintainer a proposal from the chat names, holds no role in the policy that may make it.
- `WORDS_MISSING`: A person's move needs your own words, given with --say: not empty, and valid UTF-8 text.
- `WORDS_COPIED`: The words given are the example that help prints, not your own.
- `SETTINGS_INVALID`: A settings file does not read or validate.
- `SETTINGS_KEY_NOT_PERSONAL`: A personal file holds a key that only the project file may set.
- `ALIAS_MISMATCH`: The personal file names another maintainer than its directory.
- `ROLE_NOT_ENFORCED`: The policy lists a supervisor, a role Fabrewk does not enforce yet.
- `POLICY_UNCOMMITTED`: The project file is not as committed at the record branch's head.
- `WIDENING_UNNAMED`: A change widens authority without being named.
- `SIGNATURE_UNCONFIRMED`: The move an agent carries is signed by the SSH agent alone, and it gave no signature: no SSH agent is reachable (SSH_AUTH_SOCK), it does not hold the key Git signs with, or the use of the key was not confirmed.
- `MOVE_NOT_ALLOWED`: The transition table does not allow this move from the subject's state.
- `RECORD_ABSENT`: There is no record here.
- `INSTALLATION_INCOMPLETE`: An apply began here and did not finish, so no other command may write until it does.
- `POLICY_ABSENT`: No policy is adopted, so there is no effective configuration and no maintainer.
- `RECORD_BROKEN`: The record is broken: its files are not one unbroken chain.
- `RECORD_DIGEST_MISMATCH`: An event file's content is not the one its name records.
- `RECORD_NONCANONICAL`: An event file is not in canonical form, so its digest cannot be trusted.
- `RECORD_FORK`: Two events stand at the same place of one stream: two clones wrote there.
- `RECORD_TRANSITION_INVALID`: An event stands where the transition table does not allow it.
- `ATTEMPT_ENDED`: The record ends an attempt that is not open.
- `RECORD_SIGNATURE_INVALID`: A person's event is not signed by the key and role the policy gives its signer.
- `RECORD_VERSION_UNKNOWN`: An event is not of a schema this version of Fabrewk knows.
- `RECORD_ID_COLLISION`: Two stages or two tasks were given the same identifier.
- `RECORD_ROLLBACK`: The record lost events it held before: a rollback.
- `MARK_INVALID`: This machine's mark of the record (local/cache/heads.json) is damaged or names an event the record does not hold there.
- `CHECK_UNKNOWN`: A verification could not run, so its result is unknown, and an unknown result is never a pass.
- `DOMAIN_NOT_IGNORED`: The product's repository does not ignore .brewstillery/, so a commit there would publish it.
- `NOT_A_REPOSITORY`: This is not the root of the repository's main working tree.
- `HEAD_DETACHED`: Git's head names no branch, so there is no record branch.
- `PRIVATE_FOLDER_PERMISSIONS`: The private folder gives access to someone other than its owner, so Fabrewk does not read it.
- `LOCK_HELD`: Another Fabrewk command holds the lock of this repository's record, or another task is running: one writer and one run at a time.
- `RECORD_HEAD_MOVED`: Something wrote in the record without its lock while this command ran; this command wrote nothing.
- `RECORD_COMMIT_RACE`: The branch moved while Fabrewk committed the record; its events are written but not committed.
- `TOOL_FAILED`: An external tool failed; what it printed is kept as evidence, never shown here.
- `TOOL_MISSING`: A tool this needs is not on this machine.

## `fabrewk propose <file> [--json]`

Proposes a stage and its tasks, or tasks for a stage of the record, or an edit a maestro asked for in the chat, from a JSON file; it authorizes nothing.

- `<file>`: The JSON file that describes the stage and its tasks, or the edit asked in the chat; its formats are below.
- `--json`: Gives the output as one JSON document with a schema field.
- `--help`: Shows this help.

Moves it may cause: `stage-proposed` (stage proposed), `task-proposed` (task proposed), `proposal-recorded` (proposal recorded).

Documents with --json: `fabrewk.proposed/2`, `fabrewk.asked/1`

The file's format

```text
stage: an object with these fields, or the identifier (s-…) of a stage of the record
  lang: a language tag (BCP 47)
  goal: text
  budget: an object with these fields
    dispatches: a whole number, 1 or more
    minutes: a whole number, 1 or more
    tokens (optional): a whole number, 1 or more
  checks: an object whose fields each hold an object with these fields
    command: a list, each item text
    network: true or false
    minutes: a whole number, 1 or more
    tools: a list, each item text
  settings: an object whose fields each hold a setting's value
tasks: a list of one task or more, each an object with these fields
  name (optional): a name for the task, which a later task of the file may give among its dependencies
  lang: a language tag (BCP 47)
  goal: text
  requirements: a list, each item an object with these fields
    text: text
    criterion: text
  base: a commit (40 or 64 hexadecimal digits), or null
  dependencies: a list, each item a task's identifier (t-…), or the name of a task above it in the file
  allowed: a list, each item text
  profiles: an object with these fields
    build: text
    review: text
  checks: a list, each item text
  limits: an object with these fields
    rounds: a whole number, 1 or more
    dispatches: a whole number, 1 or more
    minutes: a whole number, 1 or more
    tokens (optional): a whole number, 1 or more
  delegationLanguage: a language tag (BCP 47)
  settings: an object whose fields each hold a setting's value

The file of an edit asked in the chat, instead: an object with these fields; asked holds the alias of the maintainer who asked for it, their words as given, which the record keeps with the proposal, and the words' language tag; edit is drafted as in a sweep's answer
  agent: an object with these fields
    tool: text
    provider: text
    model: text
  asked: an object with these fields
    alias: text
    text: text
    lang: a language tag (BCP 47)
  edit: an object with these fields
    target: text
    base: hexadecimal digits
    units: a list, each item an object with these fields
      kind: text
      n (optional): a whole number, 1 or more
      m (optional): a whole number, 1 or more
      name (optional): text
      files (optional): a list, each item an object with these fields, or null
      assessment (optional): an object with these fields
        permissions: text
        provenance: text
        version: text
        effects: text
      table (optional): text
      text: text, or null
    keys: a list, each item an object with these fields
      point: text
      key: text
    result: hexadecimal digits
```

Refusals

- `STAGE_CLOSED`: The stage is closed, so no task can be added to it.
- `TASK_INVALID`: A stage's or a task's fields are not valid.
- `PROTECTED_PATH`: The allowed files, or the agent's copy, reach a protected path (.git or .brewstillery).
- `PROTECTED_PATH_WILDCARD`: A wildcard among the allowed files matches a protected path or name.
- `CHECK_DUPLICATE`: One check has two different definitions.
- `ANSWER_INVALID`: The answer file does not have the shape sweep reads, or one of its texts would break the fermento's parts: a Maestro or Agent heading, a line MAESTRO: or AGENT:, or the old separator's marker.
- `MAINTAINER_UNLISTED`: That alias is no maintainer of the policy in force.
- `ROLE_FORBIDDEN`: The key signing this move, or the maintainer a proposal from the chat names, holds no role in the policy that may make it.
- `RECORD_ABSENT`: There is no record here.
- `INSTALLATION_INCOMPLETE`: An apply began here and did not finish, so no other command may write until it does.
- `POLICY_ABSENT`: No policy is adopted, so there is no effective configuration and no maintainer.
- `RECORD_BROKEN`: The record is broken: its files are not one unbroken chain.
- `RECORD_DIGEST_MISMATCH`: An event file's content is not the one its name records.
- `RECORD_NONCANONICAL`: An event file is not in canonical form, so its digest cannot be trusted.
- `RECORD_FORK`: Two events stand at the same place of one stream: two clones wrote there.
- `RECORD_TRANSITION_INVALID`: An event stands where the transition table does not allow it.
- `ATTEMPT_ENDED`: The record ends an attempt that is not open.
- `RECORD_SIGNATURE_INVALID`: A person's event is not signed by the key and role the policy gives its signer.
- `RECORD_VERSION_UNKNOWN`: An event is not of a schema this version of Fabrewk knows.
- `RECORD_ID_COLLISION`: Two stages or two tasks were given the same identifier.
- `RECORD_ROLLBACK`: The record lost events it held before: a rollback.
- `MARK_INVALID`: This machine's mark of the record (local/cache/heads.json) is damaged or names an event the record does not hold there.
- `CHECK_UNKNOWN`: A verification could not run, so its result is unknown, and an unknown result is never a pass.
- `DOMAIN_NOT_IGNORED`: The product's repository does not ignore .brewstillery/, so a commit there would publish it.
- `NOT_A_REPOSITORY`: This is not the root of the repository's main working tree.
- `HEAD_DETACHED`: Git's head names no branch, so there is no record branch.
- `PRIVATE_FOLDER_PERMISSIONS`: The private folder gives access to someone other than its owner, so Fabrewk does not read it.
- `SETTINGS_INVALID`: A settings file does not read or validate.
- `LOCK_HELD`: Another Fabrewk command holds the lock of this repository's record, or another task is running: one writer and one run at a time.
- `RECORD_HEAD_MOVED`: Something wrote in the record without its lock while this command ran; this command wrote nothing.
- `RECORD_COMMIT_RACE`: The branch moved while Fabrewk committed the record; its events are written but not committed.
- `TOOL_FAILED`: An external tool failed; what it printed is kept as evidence, never shown here.
- `TOOL_MISSING`: A tool this needs is not on this machine.

## `fabrewk authorize <id> [--seen <digest>] --say <words> [--say-lang <tag>] [--widen <key>]… [--run] [--json]`

A maestro, or an agent inside the approved formula, authorizes a task, or a stage and its tasks, as status showed it; only a maestro names a widening.

- `<id>`: The task or the stage, by its identifier (t-… or s-…).
- `--seen <digest>`: The digest that status printed of what you read; if the subject changed since, the move is refused. Left out on a terminal, what the move binds is shown first.
- `--say <words>`: Your own words for this decision, kept verbatim and signed. Words copied from an example, such as “I agree.”, are refused. Left out on a terminal, they are asked. An agent gives them only to carry a person's move: the words that person said in the chat or the fermento, as given; the SSH agent then signs it, once the person confirms the use of their key.
- `--say-lang <tag>`: The language tag of your words; by default, your languages.agentInteraction.
- `--widen <key>`: Names a widening of authority this move makes, by its key path; give it once for each.
- `--run`: Starts the run in the same command, after the authorization.
- `--json`: Gives the output as one JSON document with a schema field.
- `--help`: Shows this help.

Your words: They say why you authorize the task or the stage as status showed it. The record keeps them verbatim, signed with your key, with the authorization, and names each widening you make. An agent inside the approved formula authorizes with none.

Moves it may cause: `task-authorized` (task authorized), `stage-authorized` (stage authorized), `run-started` (run started), `attempt-started` (attempt started), `attempt-ended` (attempt ended), `candidate-recorded` (candidate recorded), `check-recorded` (check recorded), `review-recorded` (review recorded), `task-verified` (task verified), `task-halted` (task halted).

Documents with --json: `fabrewk.authorized/3`

Refusals

- `AGENT_ENVIRONMENT`: This runs inside an extension, which never carries a person's move, or inside an agent for an installation, which the person makes in their own terminal; their markers are in the environment. The check is cooperative: a process can clear its environment.
- `MOVE_NOT_ALLOWED`: The transition table does not allow this move from the subject's state.
- `ROLE_FORBIDDEN`: The key signing this move, or the maintainer a proposal from the chat names, holds no role in the policy that may make it.
- `WORDS_MISSING`: A person's move needs your own words, given with --say: not empty, and valid UTF-8 text.
- `WORDS_COPIED`: The words given are the example that help prints, not your own.
- `BOUND_EXCEEDED`: The move is outside what the approved formula lets an agent do: no cut of it is in progress, or the move goes beyond a bound of the cut's phase, which the detail names.
- `TASK_CHANGED`: The task, or its stream's head, changed after it was shown.
- `CHECK_DUPLICATE`: One check has two different definitions.
- `PROTECTED_PATH`: The allowed files, or the agent's copy, reach a protected path (.git or .brewstillery).
- `PROTECTED_PATH_WILDCARD`: A wildcard among the allowed files matches a protected path or name.
- `WIDENING_UNNAMED`: A change widens authority without being named.
- `LIMIT_UNOBSERVABLE`: A token limit is set for a tool that does not report the tokens it uses, so the limit could not be kept.
- `DEPENDENCY_OPEN`: A task it depends on is not integrated yet.
- `BASE_MOVED`: The product at the record branch's head is not the one the task's base, or the last of its dependencies' integrations, left.
- `LOCK_HELD`: Another Fabrewk command holds the lock of this repository's record, or another task is running: one writer and one run at a time.
- `ALAMBIQUE_UNAPPROVED`: The alambique is not the text a maestro last approved: it changed by hand, or it was never approved.
- `FORMULA_UNAPPROVED`: The formula is not the text a maestro last approved: it changed, or it was never approved.
- `SIGNATURE_UNCONFIRMED`: The move an agent carries is signed by the SSH agent alone, and it gave no signature: no SSH agent is reachable (SSH_AUTH_SOCK), it does not hold the key Git signs with, or the use of the key was not confirmed.
- `RECORD_ABSENT`: There is no record here.
- `INSTALLATION_INCOMPLETE`: An apply began here and did not finish, so no other command may write until it does.
- `POLICY_ABSENT`: No policy is adopted, so there is no effective configuration and no maintainer.
- `RECORD_BROKEN`: The record is broken: its files are not one unbroken chain.
- `RECORD_DIGEST_MISMATCH`: An event file's content is not the one its name records.
- `RECORD_NONCANONICAL`: An event file is not in canonical form, so its digest cannot be trusted.
- `RECORD_FORK`: Two events stand at the same place of one stream: two clones wrote there.
- `RECORD_TRANSITION_INVALID`: An event stands where the transition table does not allow it.
- `ATTEMPT_ENDED`: The record ends an attempt that is not open.
- `RECORD_SIGNATURE_INVALID`: A person's event is not signed by the key and role the policy gives its signer.
- `RECORD_VERSION_UNKNOWN`: An event is not of a schema this version of Fabrewk knows.
- `RECORD_ID_COLLISION`: Two stages or two tasks were given the same identifier.
- `RECORD_ROLLBACK`: The record lost events it held before: a rollback.
- `MARK_INVALID`: This machine's mark of the record (local/cache/heads.json) is damaged or names an event the record does not hold there.
- `CHECK_UNKNOWN`: A verification could not run, so its result is unknown, and an unknown result is never a pass.
- `DOMAIN_NOT_IGNORED`: The product's repository does not ignore .brewstillery/, so a commit there would publish it.
- `NOT_A_REPOSITORY`: This is not the root of the repository's main working tree.
- `HEAD_DETACHED`: Git's head names no branch, so there is no record branch.
- `PRIVATE_FOLDER_PERMISSIONS`: The private folder gives access to someone other than its owner, so Fabrewk does not read it.
- `SETTINGS_INVALID`: A settings file does not read or validate.
- `RECORD_HEAD_MOVED`: Something wrote in the record without its lock while this command ran; this command wrote nothing.
- `RECORD_COMMIT_RACE`: The branch moved while Fabrewk committed the record; its events are written but not committed.
- `TOOL_FAILED`: An external tool failed; what it printed is kept as evidence, never shown here.
- `TOOL_MISSING`: A tool this needs is not on this machine.

## `fabrewk accept <task> [--seen <digest>] --say <words> [--say-lang <tag>] [--json]`

A maestro, or an agent inside the approved formula once the task is verified, accepts a task's candidate as status showed it, and Fabrewk integrates it into the record branch.

- `<task>`: The task, by its identifier (t-…).
- `--seen <digest>`: The digest that status printed of what you read; if the subject changed since, the move is refused. Left out on a terminal, what the move binds is shown first.
- `--say <words>`: Your own words for this decision, kept verbatim and signed. Words copied from an example, such as “I agree.”, are refused. Left out on a terminal, they are asked. An agent gives them only to carry a person's move: the words that person said in the chat or the fermento, as given; the SSH agent then signs it, once the person confirms the use of their key.
- `--say-lang <tag>`: The language tag of your words; by default, your languages.agentInteraction.
- `--json`: Gives the output as one JSON document with a schema field.
- `--help`: Shows this help.

Your words: They say why you accept the task's candidate as status showed it. The record keeps them verbatim, signed with your key, with the acceptance, and Fabrewk integrates the candidate. An agent inside the approved formula accepts a verified task with none.

Moves it may cause: `task-accepted` (task accepted), `merge-failed` (integration failed), `task-integrated` (task integrated).

Documents with --json: `fabrewk.accepted/1`

Refusals

- `AGENT_ENVIRONMENT`: This runs inside an extension, which never carries a person's move, or inside an agent for an installation, which the person makes in their own terminal; their markers are in the environment. The check is cooperative: a process can clear its environment.
- `MOVE_NOT_ALLOWED`: The transition table does not allow this move from the subject's state.
- `ROLE_FORBIDDEN`: The key signing this move, or the maintainer a proposal from the chat names, holds no role in the policy that may make it.
- `WORDS_MISSING`: A person's move needs your own words, given with --say: not empty, and valid UTF-8 text.
- `WORDS_COPIED`: The words given are the example that help prints, not your own.
- `BOUND_EXCEEDED`: The move is outside what the approved formula lets an agent do: no cut of it is in progress, or the move goes beyond a bound of the cut's phase, which the detail names.
- `TASK_CHANGED`: The task, or its stream's head, changed after it was shown.
- `EVIDENCE_STALE`: A check's identity no longer matches: the candidate's product tree, the check's definition, the policy, a named tool's version or the platform changed.
- `ALAMBIQUE_UNAPPROVED`: The alambique is not the text a maestro last approved: it changed by hand, or it was never approved.
- `FORMULA_UNAPPROVED`: The formula is not the text a maestro last approved: it changed, or it was never approved.
- `PROTECTED_PATH`: The allowed files, or the agent's copy, reach a protected path (.git or .brewstillery).
- `PROTECTED_PATH_WILDCARD`: A wildcard among the allowed files matches a protected path or name.
- `LANE_VIOLATION`: The agent's copy changes a file outside the task's allowed files, a path that is not valid text, or leaves an entry that is not a file, a link or a directory.
- `BASE_MOVED`: The product at the record branch's head is not the one the task's base, or the last of its dependencies' integrations, left.
- `WORKTREE_DIRTY`: A file the integration would write holds, in the working tree or the index, neither the base's content nor the candidate's: an edit of the person's, which is never overwritten.
- `SIGNATURE_UNCONFIRMED`: The move an agent carries is signed by the SSH agent alone, and it gave no signature: no SSH agent is reachable (SSH_AUTH_SOCK), it does not hold the key Git signs with, or the use of the key was not confirmed.
- `RECORD_ABSENT`: There is no record here.
- `INSTALLATION_INCOMPLETE`: An apply began here and did not finish, so no other command may write until it does.
- `POLICY_ABSENT`: No policy is adopted, so there is no effective configuration and no maintainer.
- `RECORD_BROKEN`: The record is broken: its files are not one unbroken chain.
- `RECORD_DIGEST_MISMATCH`: An event file's content is not the one its name records.
- `RECORD_NONCANONICAL`: An event file is not in canonical form, so its digest cannot be trusted.
- `RECORD_FORK`: Two events stand at the same place of one stream: two clones wrote there.
- `RECORD_TRANSITION_INVALID`: An event stands where the transition table does not allow it.
- `ATTEMPT_ENDED`: The record ends an attempt that is not open.
- `RECORD_SIGNATURE_INVALID`: A person's event is not signed by the key and role the policy gives its signer.
- `RECORD_VERSION_UNKNOWN`: An event is not of a schema this version of Fabrewk knows.
- `RECORD_ID_COLLISION`: Two stages or two tasks were given the same identifier.
- `RECORD_ROLLBACK`: The record lost events it held before: a rollback.
- `MARK_INVALID`: This machine's mark of the record (local/cache/heads.json) is damaged or names an event the record does not hold there.
- `CHECK_UNKNOWN`: A verification could not run, so its result is unknown, and an unknown result is never a pass.
- `DOMAIN_NOT_IGNORED`: The product's repository does not ignore .brewstillery/, so a commit there would publish it.
- `NOT_A_REPOSITORY`: This is not the root of the repository's main working tree.
- `HEAD_DETACHED`: Git's head names no branch, so there is no record branch.
- `PRIVATE_FOLDER_PERMISSIONS`: The private folder gives access to someone other than its owner, so Fabrewk does not read it.
- `SETTINGS_INVALID`: A settings file does not read or validate.
- `LOCK_HELD`: Another Fabrewk command holds the lock of this repository's record, or another task is running: one writer and one run at a time.
- `RECORD_HEAD_MOVED`: Something wrote in the record without its lock while this command ran; this command wrote nothing.
- `RECORD_COMMIT_RACE`: The branch moved while Fabrewk committed the record; its events are written but not committed.
- `TOOL_FAILED`: An external tool failed; what it printed is kept as evidence, never shown here.
- `TOOL_MISSING`: A tool this needs is not on this machine.

## `fabrewk reject <task> --say <words> [--say-lang <tag>] [--json]`

A maestro rejects a task, saying why, or an agent inside the approved formula rejects it.

- `<task>`: The task, by its identifier (t-…).
- `--say <words>`: Your own words for this decision, kept verbatim and signed. Words copied from an example, such as “I agree.”, are refused. Left out on a terminal, they are asked. An agent gives them only to carry a person's move: the words that person said in the chat or the fermento, as given; the SSH agent then signs it, once the person confirms the use of their key.
- `--say-lang <tag>`: The language tag of your words; by default, your languages.agentInteraction.
- `--json`: Gives the output as one JSON document with a schema field.
- `--help`: Shows this help.

Your words: They say why you reject the task: what is wrong, so that whoever corrects it knows. The record keeps them verbatim, signed with your key, with the rejection.

Moves it may cause: `task-rejected` (task rejected).

Documents with --json: `fabrewk.rejected/2`

Refusals

- `AGENT_ENVIRONMENT`: This runs inside an extension, which never carries a person's move, or inside an agent for an installation, which the person makes in their own terminal; their markers are in the environment. The check is cooperative: a process can clear its environment.
- `MOVE_NOT_ALLOWED`: The transition table does not allow this move from the subject's state.
- `ROLE_FORBIDDEN`: The key signing this move, or the maintainer a proposal from the chat names, holds no role in the policy that may make it.
- `WORDS_MISSING`: A person's move needs your own words, given with --say: not empty, and valid UTF-8 text.
- `WORDS_COPIED`: The words given are the example that help prints, not your own.
- `BOUND_EXCEEDED`: The move is outside what the approved formula lets an agent do: no cut of it is in progress, or the move goes beyond a bound of the cut's phase, which the detail names.
- `MERGE_IN_PROGRESS`: The task's current candidate is accepted, and its integration may be halfway done.
- `SIGNATURE_UNCONFIRMED`: The move an agent carries is signed by the SSH agent alone, and it gave no signature: no SSH agent is reachable (SSH_AUTH_SOCK), it does not hold the key Git signs with, or the use of the key was not confirmed.
- `RECORD_ABSENT`: There is no record here.
- `INSTALLATION_INCOMPLETE`: An apply began here and did not finish, so no other command may write until it does.
- `POLICY_ABSENT`: No policy is adopted, so there is no effective configuration and no maintainer.
- `RECORD_BROKEN`: The record is broken: its files are not one unbroken chain.
- `RECORD_DIGEST_MISMATCH`: An event file's content is not the one its name records.
- `RECORD_NONCANONICAL`: An event file is not in canonical form, so its digest cannot be trusted.
- `RECORD_FORK`: Two events stand at the same place of one stream: two clones wrote there.
- `RECORD_TRANSITION_INVALID`: An event stands where the transition table does not allow it.
- `ATTEMPT_ENDED`: The record ends an attempt that is not open.
- `RECORD_SIGNATURE_INVALID`: A person's event is not signed by the key and role the policy gives its signer.
- `RECORD_VERSION_UNKNOWN`: An event is not of a schema this version of Fabrewk knows.
- `RECORD_ID_COLLISION`: Two stages or two tasks were given the same identifier.
- `RECORD_ROLLBACK`: The record lost events it held before: a rollback.
- `MARK_INVALID`: This machine's mark of the record (local/cache/heads.json) is damaged or names an event the record does not hold there.
- `CHECK_UNKNOWN`: A verification could not run, so its result is unknown, and an unknown result is never a pass.
- `DOMAIN_NOT_IGNORED`: The product's repository does not ignore .brewstillery/, so a commit there would publish it.
- `NOT_A_REPOSITORY`: This is not the root of the repository's main working tree.
- `HEAD_DETACHED`: Git's head names no branch, so there is no record branch.
- `PRIVATE_FOLDER_PERMISSIONS`: The private folder gives access to someone other than its owner, so Fabrewk does not read it.
- `SETTINGS_INVALID`: A settings file does not read or validate.
- `LOCK_HELD`: Another Fabrewk command holds the lock of this repository's record, or another task is running: one writer and one run at a time.
- `RECORD_HEAD_MOVED`: Something wrote in the record without its lock while this command ran; this command wrote nothing.
- `RECORD_COMMIT_RACE`: The branch moved while Fabrewk committed the record; its events are written but not committed.
- `TOOL_FAILED`: An external tool failed; what it printed is kept as evidence, never shown here.
- `TOOL_MISSING`: A tool this needs is not on this machine.

## `fabrewk run <id> --say <words> [--say-lang <tag>] [--json]`

A maestro, or an agent inside the approved formula, starts the confined run of an authorized task, or of a stage's next one, or finishes the integration of an accepted task.

- `<id>`: The task or the stage, by its identifier (t-… or s-…).
- `--say <words>`: Your own words for this decision, kept verbatim and signed. Words copied from an example, such as “I agree.”, are refused. Left out on a terminal, they are asked. An agent gives them only to carry a person's move: the words that person said in the chat or the fermento, as given; the SSH agent then signs it, once the person confirms the use of their key.
- `--say-lang <tag>`: The language tag of your words; by default, your languages.agentInteraction.
- `--json`: Gives the output as one JSON document with a schema field.
- `--help`: Shows this help.

Your words: They say why you start the run of an authorized task: the record keeps them verbatim, signed with your key. Finishing the integration of an accepted task asks for them too, and the record keeps only Fabrewk's events of it (D-087 point 2). An agent inside the approved formula runs with none.

Moves it may cause: `run-started` (run started), `attempt-started` (attempt started), `attempt-ended` (attempt ended), `candidate-recorded` (candidate recorded), `check-recorded` (check recorded), `review-recorded` (review recorded), `task-verified` (task verified), `task-halted` (task halted), `merge-failed` (integration failed), `task-integrated` (task integrated).

Documents with --json: `fabrewk.run/2`, `fabrewk.accepted/1`

Refusals

- `AGENT_ENVIRONMENT`: This runs inside an extension, which never carries a person's move, or inside an agent for an installation, which the person makes in their own terminal; their markers are in the environment. The check is cooperative: a process can clear its environment.
- `MOVE_NOT_ALLOWED`: The transition table does not allow this move from the subject's state.
- `ROLE_FORBIDDEN`: The key signing this move, or the maintainer a proposal from the chat names, holds no role in the policy that may make it.
- `WORDS_MISSING`: A person's move needs your own words, given with --say: not empty, and valid UTF-8 text.
- `WORDS_COPIED`: The words given are the example that help prints, not your own.
- `BOUND_EXCEEDED`: The move is outside what the approved formula lets an agent do: no cut of it is in progress, or the move goes beyond a bound of the cut's phase, which the detail names.
- `DEPENDENCY_OPEN`: A task it depends on is not integrated yet.
- `BASE_MOVED`: The product at the record branch's head is not the one the task's base, or the last of its dependencies' integrations, left.
- `LOCK_HELD`: Another Fabrewk command holds the lock of this repository's record, or another task is running: one writer and one run at a time.
- `WIDENING_UNNAMED`: A change widens authority without being named.
- `ALAMBIQUE_UNAPPROVED`: The alambique is not the text a maestro last approved: it changed by hand, or it was never approved.
- `FORMULA_UNAPPROVED`: The formula is not the text a maestro last approved: it changed, or it was never approved.
- `ROUNDS_EXHAUSTED`: The task's review rounds since its authorization are spent; no round more is started.
- `BUDGET_EXHAUSTED`: The task's or its stage's dispatches, minutes or tokens are spent, or what was spent cannot be known; nothing more is dispatched.
- `PROVIDER_MISSING`: review.differentProvider is require, and the review profile's provider is the builder's, or its tool is absent.
- `CHECK_DUPLICATE`: One check has two different definitions.
- `SIGNATURE_UNCONFIRMED`: The move an agent carries is signed by the SSH agent alone, and it gave no signature: no SSH agent is reachable (SSH_AUTH_SOCK), it does not hold the key Git signs with, or the use of the key was not confirmed.
- `RECORD_ABSENT`: There is no record here.
- `INSTALLATION_INCOMPLETE`: An apply began here and did not finish, so no other command may write until it does.
- `POLICY_ABSENT`: No policy is adopted, so there is no effective configuration and no maintainer.
- `RECORD_BROKEN`: The record is broken: its files are not one unbroken chain.
- `RECORD_DIGEST_MISMATCH`: An event file's content is not the one its name records.
- `RECORD_NONCANONICAL`: An event file is not in canonical form, so its digest cannot be trusted.
- `RECORD_FORK`: Two events stand at the same place of one stream: two clones wrote there.
- `RECORD_TRANSITION_INVALID`: An event stands where the transition table does not allow it.
- `ATTEMPT_ENDED`: The record ends an attempt that is not open.
- `RECORD_SIGNATURE_INVALID`: A person's event is not signed by the key and role the policy gives its signer.
- `RECORD_VERSION_UNKNOWN`: An event is not of a schema this version of Fabrewk knows.
- `RECORD_ID_COLLISION`: Two stages or two tasks were given the same identifier.
- `RECORD_ROLLBACK`: The record lost events it held before: a rollback.
- `MARK_INVALID`: This machine's mark of the record (local/cache/heads.json) is damaged or names an event the record does not hold there.
- `CHECK_UNKNOWN`: A verification could not run, so its result is unknown, and an unknown result is never a pass.
- `DOMAIN_NOT_IGNORED`: The product's repository does not ignore .brewstillery/, so a commit there would publish it.
- `NOT_A_REPOSITORY`: This is not the root of the repository's main working tree.
- `HEAD_DETACHED`: Git's head names no branch, so there is no record branch.
- `PRIVATE_FOLDER_PERMISSIONS`: The private folder gives access to someone other than its owner, so Fabrewk does not read it.
- `SETTINGS_INVALID`: A settings file does not read or validate.
- `RECORD_HEAD_MOVED`: Something wrote in the record without its lock while this command ran; this command wrote nothing.
- `RECORD_COMMIT_RACE`: The branch moved while Fabrewk committed the record; its events are written but not committed.
- `TOOL_FAILED`: An external tool failed; what it printed is kept as evidence, never shown here.
- `TOOL_MISSING`: A tool this needs is not on this machine.

## `fabrewk sweep <alias> --answer <file> [--json]`

Records the integrator's answer to one maintainer's fermento: what it recommends and the edits it drafts, and writes the answer under the fermento's Agent heading, which no commit ever takes, converting once a fermento of an earlier form.

- `<alias>`: The maintainer, by alias.
- `--answer <file>`: The JSON file with the integrator's answer; its format is below.
- `--json`: Gives the output as one JSON document with a schema field.
- `--help`: Shows this help.

Moves it may cause: `sweep-recorded` (sweep recorded), `proposal-recorded` (proposal recorded), `proposal-withdrawn` (proposal withdrawn).

Documents with --json: `fabrewk.swept/3`

The file's format

```text
The answer file: an object with these fields
  agent: an object with these fields
    tool: text
    provider: text
    model: text
  ideas: a list, each item an object with these fields
    idea: text
    recommendation: an object with these fields
      point: text
      clarify: text
      destination: text
    edit (optional): an object with these fields
      target: text
      base: hexadecimal digits
      units: a list, each item an object with these fields
        kind: text
        n (optional): a whole number, 1 or more
        m (optional): a whole number, 1 or more
        name (optional): text
        files (optional): a list, each item an object with these fields, or null
        assessment (optional): an object with these fields
          permissions: text
          provenance: text
          version: text
          effects: text
        table (optional): text
        text: text, or null
      keys: a list, each item an object with these fields
        point: text
        key: text
      result: hexadecimal digits
  withdraw (optional): a list, each item a proposal's identifier (p-…)

Each idea is a passage of the maintainer's text, as it stands and once in their input, numbered or not; the ideas go in the order the integrator answers them, and the record keeps only each one's digest. withdraw withdraws pending proposals of that fermento. An edit's unit is the opening (kind opening), a section (kind section, n), a point (kind point, n and m), a rule (kind rule, n; a text of null removes it) or the formula's whole text (kind formula); target is alambique, rules, formula or extensions, a rules edit holds rule units only and a formula edit its one formula unit. An extensions edit holds one unit, named (name) and assessed (assessment: permissions, provenance, version, effects): a skill (kind skill, text null, files each with its path and text, SKILL.md among them; files null removes it), whose base and result are the digests of its files before and after, or a declaration (kind declaration, table globals, models, profiles or checks, globals when absent; text the table [<table>.<name>] alone; null removes it), whose base is the policy in force and result the project file it gives.```

Refusals

- `ALIAS_INVALID`: A name that is not a valid alias: lowercase letters, digits and single hyphens, starting with a letter, at most 32 characters, and not a reserved name.
- `MAINTAINER_UNLISTED`: That alias is no maintainer of the policy in force.
- `FERMENTO_MISSING`: The maintainer's fermento.md is not a regular file, or is reached through a link.
- `SEPARATOR_MISSING`: The fermento has no Maestro heading or no Agent heading, alone on its line outside fenced code blocks.
- `SEPARATOR_AMBIGUOUS`: The Maestro heading or the Agent heading stands more than once outside fenced code blocks, or the old separator stands more than once.
- `SEPARATOR_DAMAGED`: The Agent heading stands above the Maestro heading, or the lines around the old separator's marker are not a rendering Fabrewk writes, or the file is not valid text.
- `ANSWER_INVALID`: The answer file does not have the shape sweep reads, or one of its texts would break the fermento's parts: a Maestro or Agent heading, a line MAESTRO: or AGENT:, or the old separator's marker.
- `POINT_CHANGED`: An idea of the answer does not stand, as given, exactly once in the fermento's input.
- `PROPOSAL_UNKNOWN`: No proposal of the record has that identifier.
- `MOVE_NOT_ALLOWED`: The transition table does not allow this move from the subject's state.
- `INPUT_CHANGED`: The fermento's input changed while the sweep ran.
- `RECORD_ABSENT`: There is no record here.
- `INSTALLATION_INCOMPLETE`: An apply began here and did not finish, so no other command may write until it does.
- `POLICY_ABSENT`: No policy is adopted, so there is no effective configuration and no maintainer.
- `RECORD_BROKEN`: The record is broken: its files are not one unbroken chain.
- `RECORD_DIGEST_MISMATCH`: An event file's content is not the one its name records.
- `RECORD_NONCANONICAL`: An event file is not in canonical form, so its digest cannot be trusted.
- `RECORD_FORK`: Two events stand at the same place of one stream: two clones wrote there.
- `RECORD_TRANSITION_INVALID`: An event stands where the transition table does not allow it.
- `ATTEMPT_ENDED`: The record ends an attempt that is not open.
- `RECORD_SIGNATURE_INVALID`: A person's event is not signed by the key and role the policy gives its signer.
- `RECORD_VERSION_UNKNOWN`: An event is not of a schema this version of Fabrewk knows.
- `RECORD_ID_COLLISION`: Two stages or two tasks were given the same identifier.
- `RECORD_ROLLBACK`: The record lost events it held before: a rollback.
- `MARK_INVALID`: This machine's mark of the record (local/cache/heads.json) is damaged or names an event the record does not hold there.
- `CHECK_UNKNOWN`: A verification could not run, so its result is unknown, and an unknown result is never a pass.
- `DOMAIN_NOT_IGNORED`: The product's repository does not ignore .brewstillery/, so a commit there would publish it.
- `NOT_A_REPOSITORY`: This is not the root of the repository's main working tree.
- `HEAD_DETACHED`: Git's head names no branch, so there is no record branch.
- `PRIVATE_FOLDER_PERMISSIONS`: The private folder gives access to someone other than its owner, so Fabrewk does not read it.
- `SETTINGS_INVALID`: A settings file does not read or validate.
- `LOCK_HELD`: Another Fabrewk command holds the lock of this repository's record, or another task is running: one writer and one run at a time.
- `RECORD_HEAD_MOVED`: Something wrote in the record without its lock while this command ran; this command wrote nothing.
- `RECORD_COMMIT_RACE`: The branch moved while Fabrewk committed the record; its events are written but not committed.
- `TOOL_FAILED`: An external tool failed; what it printed is kept as evidence, never shown here.
- `TOOL_MISSING`: A tool this needs is not on this machine.

## `fabrewk import <commit> [--json]`

Records as the formula's first approval a maestro's signed commit of FORMULA.md alone, once Git verifies it against a maestro's key in the policy in force; it takes no words and makes no new signature.

- `<commit>`: The commit, as Git names it.
- `--json`: Gives the output as one JSON document with a schema field.
- `--help`: Shows this help.

Moves it may cause: `formula-imported` (formula's approval imported).

Documents with --json: `fabrewk.imported/1`

Refusals

- `MOVE_NOT_ALLOWED`: The transition table does not allow this move from the subject's state.
- `FORMULA_BRIDGE_INVALID`: The commit is not the formula's bridge: it is not in the record branch's history, it changes more than FORMULA.md or not it, or Git does not verify its signature against a maestro's key in the policy in force.
- `RECORD_ABSENT`: There is no record here.
- `INSTALLATION_INCOMPLETE`: An apply began here and did not finish, so no other command may write until it does.
- `POLICY_ABSENT`: No policy is adopted, so there is no effective configuration and no maintainer.
- `RECORD_BROKEN`: The record is broken: its files are not one unbroken chain.
- `RECORD_DIGEST_MISMATCH`: An event file's content is not the one its name records.
- `RECORD_NONCANONICAL`: An event file is not in canonical form, so its digest cannot be trusted.
- `RECORD_FORK`: Two events stand at the same place of one stream: two clones wrote there.
- `RECORD_TRANSITION_INVALID`: An event stands where the transition table does not allow it.
- `ATTEMPT_ENDED`: The record ends an attempt that is not open.
- `RECORD_SIGNATURE_INVALID`: A person's event is not signed by the key and role the policy gives its signer.
- `RECORD_VERSION_UNKNOWN`: An event is not of a schema this version of Fabrewk knows.
- `RECORD_ID_COLLISION`: Two stages or two tasks were given the same identifier.
- `RECORD_ROLLBACK`: The record lost events it held before: a rollback.
- `MARK_INVALID`: This machine's mark of the record (local/cache/heads.json) is damaged or names an event the record does not hold there.
- `CHECK_UNKNOWN`: A verification could not run, so its result is unknown, and an unknown result is never a pass.
- `DOMAIN_NOT_IGNORED`: The product's repository does not ignore .brewstillery/, so a commit there would publish it.
- `NOT_A_REPOSITORY`: This is not the root of the repository's main working tree.
- `HEAD_DETACHED`: Git's head names no branch, so there is no record branch.
- `PRIVATE_FOLDER_PERMISSIONS`: The private folder gives access to someone other than its owner, so Fabrewk does not read it.
- `SETTINGS_INVALID`: A settings file does not read or validate.
- `LOCK_HELD`: Another Fabrewk command holds the lock of this repository's record, or another task is running: one writer and one run at a time.
- `RECORD_HEAD_MOVED`: Something wrote in the record without its lock while this command ran; this command wrote nothing.
- `RECORD_COMMIT_RACE`: The branch moved while Fabrewk committed the record; its events are written but not committed.
- `TOOL_FAILED`: An external tool failed; what it printed is kept as evidence, never shown here.
- `TOOL_MISSING`: A tool this needs is not on this machine.

## `fabrewk cut <cut> [--report] [--json]`

Records the cut of the approved formula that the integrator opens, or with --report the cut in progress done, for the maestro's audit; it authorizes nothing.

- `<cut>`: The cut, by the identifier its heading gives in FORMULA.md (as 1a).
- `--report`: Reports the cut in progress done, for the maestro's audit; without it, the cut is opened.
- `--json`: Gives the output as one JSON document with a schema field.
- `--help`: Shows this help.

Moves it may cause: `cut-recorded` (cut recorded).

Documents with --json: `fabrewk.cut/1`

Refusals

- `FORMULA_UNAPPROVED`: The formula is not the text a maestro last approved: it changed, or it was never approved.
- `CUT_UNKNOWN`: No heading of the approved formula names that cut.
- `MOVE_NOT_ALLOWED`: The transition table does not allow this move from the subject's state.
- `SUBAGENT_OUTSIDE`: A subagent in the tool's folder names a field the adapter does not know, an extension or a mode the frame never allows, or tools, a model or a mode the frame leaves out, or no frame is adopted for its tool; or a subagent of the cut before still stands as the next one opens.
- `RECORD_ABSENT`: There is no record here.
- `INSTALLATION_INCOMPLETE`: An apply began here and did not finish, so no other command may write until it does.
- `POLICY_ABSENT`: No policy is adopted, so there is no effective configuration and no maintainer.
- `RECORD_BROKEN`: The record is broken: its files are not one unbroken chain.
- `RECORD_DIGEST_MISMATCH`: An event file's content is not the one its name records.
- `RECORD_NONCANONICAL`: An event file is not in canonical form, so its digest cannot be trusted.
- `RECORD_FORK`: Two events stand at the same place of one stream: two clones wrote there.
- `RECORD_TRANSITION_INVALID`: An event stands where the transition table does not allow it.
- `ATTEMPT_ENDED`: The record ends an attempt that is not open.
- `RECORD_SIGNATURE_INVALID`: A person's event is not signed by the key and role the policy gives its signer.
- `RECORD_VERSION_UNKNOWN`: An event is not of a schema this version of Fabrewk knows.
- `RECORD_ID_COLLISION`: Two stages or two tasks were given the same identifier.
- `RECORD_ROLLBACK`: The record lost events it held before: a rollback.
- `MARK_INVALID`: This machine's mark of the record (local/cache/heads.json) is damaged or names an event the record does not hold there.
- `CHECK_UNKNOWN`: A verification could not run, so its result is unknown, and an unknown result is never a pass.
- `DOMAIN_NOT_IGNORED`: The product's repository does not ignore .brewstillery/, so a commit there would publish it.
- `NOT_A_REPOSITORY`: This is not the root of the repository's main working tree.
- `HEAD_DETACHED`: Git's head names no branch, so there is no record branch.
- `PRIVATE_FOLDER_PERMISSIONS`: The private folder gives access to someone other than its owner, so Fabrewk does not read it.
- `SETTINGS_INVALID`: A settings file does not read or validate.
- `LOCK_HELD`: Another Fabrewk command holds the lock of this repository's record, or another task is running: one writer and one run at a time.
- `RECORD_HEAD_MOVED`: Something wrote in the record without its lock while this command ran; this command wrote nothing.
- `RECORD_COMMIT_RACE`: The branch moved while Fabrewk committed the record; its events are written but not committed.
- `TOOL_FAILED`: An external tool failed; what it printed is kept as evidence, never shown here.
- `TOOL_MISSING`: A tool this needs is not on this machine.

## `fabrewk audit <cut> --verdict <verdict> --say <words> [--say-lang <tag>] [--json]`

A maestro accepts the cut the integrator reported done, rejects it or asks for changes, saying why; a cut opens only once the previous one is accepted.

- `<cut>`: The cut, by the identifier its heading gives in FORMULA.md (as 1a).
- `--verdict <verdict>`: The maestro's verdict on the cut reported: accept, reject, or changes to ask for changes.
- `--say <words>`: Your own words for this decision, kept verbatim and signed. Words copied from an example, such as “I agree.”, are refused. Left out on a terminal, they are asked. An agent gives them only to carry a person's move: the words that person said in the chat or the fermento, as given; the SSH agent then signs it, once the person confirms the use of their key.
- `--say-lang <tag>`: The language tag of your words; by default, your languages.agentInteraction.
- `--json`: Gives the output as one JSON document with a schema field.
- `--help`: Shows this help.

Your words: They say why you accept the cut, reject it or ask for changes, and, for changes, what to change. The record keeps them verbatim, signed with your key, with your verdict; the integrator works from them.

Moves it may cause: `cut-audited` (cut audited).

Documents with --json: `fabrewk.audited/1`

Refusals

- `AGENT_ENVIRONMENT`: This runs inside an extension, which never carries a person's move, or inside an agent for an installation, which the person makes in their own terminal; their markers are in the environment. The check is cooperative: a process can clear its environment.
- `FORMULA_UNAPPROVED`: The formula is not the text a maestro last approved: it changed, or it was never approved.
- `MOVE_NOT_ALLOWED`: The transition table does not allow this move from the subject's state.
- `ROLE_FORBIDDEN`: The key signing this move, or the maintainer a proposal from the chat names, holds no role in the policy that may make it.
- `WORDS_MISSING`: A person's move needs your own words, given with --say: not empty, and valid UTF-8 text.
- `WORDS_COPIED`: The words given are the example that help prints, not your own.
- `SIGNATURE_UNCONFIRMED`: The move an agent carries is signed by the SSH agent alone, and it gave no signature: no SSH agent is reachable (SSH_AUTH_SOCK), it does not hold the key Git signs with, or the use of the key was not confirmed.
- `RECORD_ABSENT`: There is no record here.
- `INSTALLATION_INCOMPLETE`: An apply began here and did not finish, so no other command may write until it does.
- `POLICY_ABSENT`: No policy is adopted, so there is no effective configuration and no maintainer.
- `RECORD_BROKEN`: The record is broken: its files are not one unbroken chain.
- `RECORD_DIGEST_MISMATCH`: An event file's content is not the one its name records.
- `RECORD_NONCANONICAL`: An event file is not in canonical form, so its digest cannot be trusted.
- `RECORD_FORK`: Two events stand at the same place of one stream: two clones wrote there.
- `RECORD_TRANSITION_INVALID`: An event stands where the transition table does not allow it.
- `ATTEMPT_ENDED`: The record ends an attempt that is not open.
- `RECORD_SIGNATURE_INVALID`: A person's event is not signed by the key and role the policy gives its signer.
- `RECORD_VERSION_UNKNOWN`: An event is not of a schema this version of Fabrewk knows.
- `RECORD_ID_COLLISION`: Two stages or two tasks were given the same identifier.
- `RECORD_ROLLBACK`: The record lost events it held before: a rollback.
- `MARK_INVALID`: This machine's mark of the record (local/cache/heads.json) is damaged or names an event the record does not hold there.
- `CHECK_UNKNOWN`: A verification could not run, so its result is unknown, and an unknown result is never a pass.
- `DOMAIN_NOT_IGNORED`: The product's repository does not ignore .brewstillery/, so a commit there would publish it.
- `NOT_A_REPOSITORY`: This is not the root of the repository's main working tree.
- `HEAD_DETACHED`: Git's head names no branch, so there is no record branch.
- `PRIVATE_FOLDER_PERMISSIONS`: The private folder gives access to someone other than its owner, so Fabrewk does not read it.
- `SETTINGS_INVALID`: A settings file does not read or validate.
- `LOCK_HELD`: Another Fabrewk command holds the lock of this repository's record, or another task is running: one writer and one run at a time.
- `RECORD_HEAD_MOVED`: Something wrote in the record without its lock while this command ran; this command wrote nothing.
- `RECORD_COMMIT_RACE`: The branch moved while Fabrewk committed the record; its events are written but not committed.
- `TOOL_FAILED`: An external tool failed; what it printed is kept as evidence, never shown here.
- `TOOL_MISSING`: A tool this needs is not on this machine.

## `fabrewk machine <file> [--say <words>] [--say-lang <tag>] [--json]`

Shows what Fabrewk would write in this machine's private folder from the file given; with a maestro's words, writes it with their signed confirmation.

- `<file>`: The machine's file the integrator proposes, outside the repository.
- `--say <words>`: Your own words for this decision, kept verbatim and signed. Words copied from an example, such as “I agree.”, are refused. Left out on a terminal, they are asked. An agent gives them only to carry a person's move: the words that person said in the chat or the fermento, as given; the SSH agent then signs it, once the person confirms the use of their key.
- `--say-lang <tag>`: The language tag of your words; by default, your languages.agentInteraction.
- `--json`: Gives the output as one JSON document with a schema field.
- `--help`: Shows this help.

Your words: They say that you confirm this machine's data as shown. The private folder keeps them verbatim, signed with your key, beside the file; nothing goes to the project's record.

Moves it may cause: none.

Documents with --json: `fabrewk.machine/1`

Refusals

- `AGENT_ENVIRONMENT`: This runs inside an extension, which never carries a person's move, or inside an agent for an installation, which the person makes in their own terminal; their markers are in the environment. The check is cooperative: a process can clear its environment.
- `POLICY_ABSENT`: No policy is adopted, so there is no effective configuration and no maintainer.
- `SETTINGS_INVALID`: A settings file does not read or validate.
- `PRIVATE_FOLDER_PERMISSIONS`: The private folder gives access to someone other than its owner, so Fabrewk does not read it.
- `ROLE_FORBIDDEN`: The key signing this move, or the maintainer a proposal from the chat names, holds no role in the policy that may make it.
- `WORDS_MISSING`: A person's move needs your own words, given with --say: not empty, and valid UTF-8 text.
- `WORDS_COPIED`: The words given are the example that help prints, not your own.
- `SIGNATURE_UNCONFIRMED`: The move an agent carries is signed by the SSH agent alone, and it gave no signature: no SSH agent is reachable (SSH_AUTH_SOCK), it does not hold the key Git signs with, or the use of the key was not confirmed.
- `MACHINE_CHANGED`: The file given is not the one shown before the maestro's words: confirming it would sign what they did not see.
- `TOOL_FAILED`: An external tool failed; what it printed is kept as evidence, never shown here.
- `TOOL_MISSING`: A tool this needs is not on this machine.

## `fabrewk discard <proposal> --say <words> [--say-lang <tag>] [--json]`

A maestro discards a pending proposal, saying why.

- `<proposal>`: The proposal, by its identifier (p-…).
- `--say <words>`: Your own words for this decision, kept verbatim and signed. Words copied from an example, such as “I agree.”, are refused. Left out on a terminal, they are asked. An agent gives them only to carry a person's move: the words that person said in the chat or the fermento, as given; the SSH agent then signs it, once the person confirms the use of their key.
- `--say-lang <tag>`: The language tag of your words; by default, your languages.agentInteraction.
- `--json`: Gives the output as one JSON document with a schema field.
- `--help`: Shows this help.

Your words: They say why you discard the proposal. The record keeps them verbatim, signed with your key, with the discard; the next sweep no longer shows the proposal.

Moves it may cause: `proposal-discarded` (proposal discarded).

Documents with --json: `fabrewk.discarded/2`

Refusals

- `AGENT_ENVIRONMENT`: This runs inside an extension, which never carries a person's move, or inside an agent for an installation, which the person makes in their own terminal; their markers are in the environment. The check is cooperative: a process can clear its environment.
- `PROPOSAL_UNKNOWN`: No proposal of the record has that identifier.
- `MOVE_NOT_ALLOWED`: The transition table does not allow this move from the subject's state.
- `ROLE_FORBIDDEN`: The key signing this move, or the maintainer a proposal from the chat names, holds no role in the policy that may make it.
- `WORDS_MISSING`: A person's move needs your own words, given with --say: not empty, and valid UTF-8 text.
- `WORDS_COPIED`: The words given are the example that help prints, not your own.
- `SIGNATURE_UNCONFIRMED`: The move an agent carries is signed by the SSH agent alone, and it gave no signature: no SSH agent is reachable (SSH_AUTH_SOCK), it does not hold the key Git signs with, or the use of the key was not confirmed.
- `RECORD_ABSENT`: There is no record here.
- `INSTALLATION_INCOMPLETE`: An apply began here and did not finish, so no other command may write until it does.
- `POLICY_ABSENT`: No policy is adopted, so there is no effective configuration and no maintainer.
- `RECORD_BROKEN`: The record is broken: its files are not one unbroken chain.
- `RECORD_DIGEST_MISMATCH`: An event file's content is not the one its name records.
- `RECORD_NONCANONICAL`: An event file is not in canonical form, so its digest cannot be trusted.
- `RECORD_FORK`: Two events stand at the same place of one stream: two clones wrote there.
- `RECORD_TRANSITION_INVALID`: An event stands where the transition table does not allow it.
- `ATTEMPT_ENDED`: The record ends an attempt that is not open.
- `RECORD_SIGNATURE_INVALID`: A person's event is not signed by the key and role the policy gives its signer.
- `RECORD_VERSION_UNKNOWN`: An event is not of a schema this version of Fabrewk knows.
- `RECORD_ID_COLLISION`: Two stages or two tasks were given the same identifier.
- `RECORD_ROLLBACK`: The record lost events it held before: a rollback.
- `MARK_INVALID`: This machine's mark of the record (local/cache/heads.json) is damaged or names an event the record does not hold there.
- `CHECK_UNKNOWN`: A verification could not run, so its result is unknown, and an unknown result is never a pass.
- `DOMAIN_NOT_IGNORED`: The product's repository does not ignore .brewstillery/, so a commit there would publish it.
- `NOT_A_REPOSITORY`: This is not the root of the repository's main working tree.
- `HEAD_DETACHED`: Git's head names no branch, so there is no record branch.
- `PRIVATE_FOLDER_PERMISSIONS`: The private folder gives access to someone other than its owner, so Fabrewk does not read it.
- `SETTINGS_INVALID`: A settings file does not read or validate.
- `LOCK_HELD`: Another Fabrewk command holds the lock of this repository's record, or another task is running: one writer and one run at a time.
- `RECORD_HEAD_MOVED`: Something wrote in the record without its lock while this command ran; this command wrote nothing.
- `RECORD_COMMIT_RACE`: The branch moved while Fabrewk committed the record; its events are written but not committed.
- `TOOL_FAILED`: An external tool failed; what it printed is kept as evidence, never shown here.
- `TOOL_MISSING`: A tool this needs is not on this machine.

## `fabrewk approve <proposal> --say <words> [--say-lang <tag>] [--json]`

A maestro approves a proposal, which applies its edit and commits the alambique or the formula alone, or approves the alambique or the formula as it stands, saying why.

- `<proposal>`: A proposal, by its identifier (p-…), or the word alambique or formula.
- `--say <words>`: Your own words for this decision, kept verbatim and signed. Words copied from an example, such as “I agree.”, are refused. Left out on a terminal, they are asked. An agent gives them only to carry a person's move: the words that person said in the chat or the fermento, as given; the SSH agent then signs it, once the person confirms the use of their key.
- `--say-lang <tag>`: The language tag of your words; by default, your languages.agentInteraction.
- `--json`: Gives the output as one JSON document with a schema field.
- `--help`: Shows this help.

Your words: They say why you approve the proposal, the alambique or the formula. The record keeps them verbatim, signed with your key, as the decision that made that text the one in force.

Moves it may cause: `proposal-incorporated` (proposal incorporated), `direct-edit-approved` (direct edit approved), `alambique-baseline` (alambique's baseline), `formula-approved` (formula approved).

Documents with --json: `fabrewk.approved/2`

Refusals

- `AGENT_ENVIRONMENT`: This runs inside an extension, which never carries a person's move, or inside an agent for an installation, which the person makes in their own terminal; their markers are in the environment. The check is cooperative: a process can clear its environment.
- `PROPOSAL_UNKNOWN`: No proposal of the record has that identifier.
- `MOVE_NOT_ALLOWED`: The transition table does not allow this move from the subject's state.
- `ROLE_FORBIDDEN`: The key signing this move, or the maintainer a proposal from the chat names, holds no role in the policy that may make it.
- `WORDS_MISSING`: A person's move needs your own words, given with --say: not empty, and valid UTF-8 text.
- `WORDS_COPIED`: The words given are the example that help prints, not your own.
- `PROPOSAL_STALE`: Another proposal changed the project rules since, or the drafted text does not give the result it predicts.
- `ALAMBIQUE_CHANGED`: The alambique, in the working tree, in the index or in the last commit, is not the text the proposal was drafted from.
- `ALAMBIQUE_UNAPPROVED`: The alambique is not the text a maestro last approved: it changed by hand, or it was never approved.
- `ALAMBIQUE_MISSING`: There is no ALAMBIQUE.md, or it is not a regular file reached without a link, or it is not valid text.
- `FORMULA_CHANGED`: The formula, in the working tree, in the index or in the last commit, is not the text the proposal was drafted from.
- `FORMULA_UNAPPROVED`: The formula is not the text a maestro last approved: it changed, or it was never approved.
- `FORMULA_MISSING`: There is no FORMULA.md, or it is not a regular file reached without a link, or it is not valid text.
- `UNIT_AMBIGUOUS`: A unit of the edit is found twice or not at all in the alambique, or two units overlap, or a rule it removes does not exist.
- `SIGNATURE_UNCONFIRMED`: The move an agent carries is signed by the SSH agent alone, and it gave no signature: no SSH agent is reachable (SSH_AUTH_SOCK), it does not hold the key Git signs with, or the use of the key was not confirmed.
- `RECORD_ABSENT`: There is no record here.
- `INSTALLATION_INCOMPLETE`: An apply began here and did not finish, so no other command may write until it does.
- `POLICY_ABSENT`: No policy is adopted, so there is no effective configuration and no maintainer.
- `RECORD_BROKEN`: The record is broken: its files are not one unbroken chain.
- `RECORD_DIGEST_MISMATCH`: An event file's content is not the one its name records.
- `RECORD_NONCANONICAL`: An event file is not in canonical form, so its digest cannot be trusted.
- `RECORD_FORK`: Two events stand at the same place of one stream: two clones wrote there.
- `RECORD_TRANSITION_INVALID`: An event stands where the transition table does not allow it.
- `ATTEMPT_ENDED`: The record ends an attempt that is not open.
- `RECORD_SIGNATURE_INVALID`: A person's event is not signed by the key and role the policy gives its signer.
- `RECORD_VERSION_UNKNOWN`: An event is not of a schema this version of Fabrewk knows.
- `RECORD_ID_COLLISION`: Two stages or two tasks were given the same identifier.
- `RECORD_ROLLBACK`: The record lost events it held before: a rollback.
- `MARK_INVALID`: This machine's mark of the record (local/cache/heads.json) is damaged or names an event the record does not hold there.
- `CHECK_UNKNOWN`: A verification could not run, so its result is unknown, and an unknown result is never a pass.
- `DOMAIN_NOT_IGNORED`: The product's repository does not ignore .brewstillery/, so a commit there would publish it.
- `NOT_A_REPOSITORY`: This is not the root of the repository's main working tree.
- `HEAD_DETACHED`: Git's head names no branch, so there is no record branch.
- `PRIVATE_FOLDER_PERMISSIONS`: The private folder gives access to someone other than its owner, so Fabrewk does not read it.
- `SETTINGS_INVALID`: A settings file does not read or validate.
- `LOCK_HELD`: Another Fabrewk command holds the lock of this repository's record, or another task is running: one writer and one run at a time.
- `RECORD_HEAD_MOVED`: Something wrote in the record without its lock while this command ran; this command wrote nothing.
- `RECORD_COMMIT_RACE`: The branch moved while Fabrewk committed the record; its events are written but not committed.
- `TOOL_FAILED`: An external tool failed; what it printed is kept as evidence, never shown here.
- `TOOL_MISSING`: A tool this needs is not on this machine.

## `fabrewk close <stage> --say <words> [--say-lang <tag>] [--json]`

A maestro, or an agent inside the approved formula, closes an authorized stage once every task has ended, every fermento was swept after the last of them, the alambique is as last approved and the record is committed.

- `<stage>`: The stage, by its identifier (s-…).
- `--say <words>`: Your own words for this decision, kept verbatim and signed. Words copied from an example, such as “I agree.”, are refused. Left out on a terminal, they are asked. An agent gives them only to carry a person's move: the words that person said in the chat or the fermento, as given; the SSH agent then signs it, once the person confirms the use of their key.
- `--say-lang <tag>`: The language tag of your words; by default, your languages.agentInteraction.
- `--json`: Gives the output as one JSON document with a schema field.
- `--help`: Shows this help.

Your words: They say why you close the stage. The record keeps them verbatim, signed with your key, with the closing. An agent inside the approved formula closes with none.

Moves it may cause: `stage-closed` (stage closed).

Documents with --json: `fabrewk.closed/2`

Refusals

- `AGENT_ENVIRONMENT`: This runs inside an extension, which never carries a person's move, or inside an agent for an installation, which the person makes in their own terminal; their markers are in the environment. The check is cooperative: a process can clear its environment.
- `MOVE_NOT_ALLOWED`: The transition table does not allow this move from the subject's state.
- `ROLE_FORBIDDEN`: The key signing this move, or the maintainer a proposal from the chat names, holds no role in the policy that may make it.
- `WORDS_MISSING`: A person's move needs your own words, given with --say: not empty, and valid UTF-8 text.
- `WORDS_COPIED`: The words given are the example that help prints, not your own.
- `BOUND_EXCEEDED`: The move is outside what the approved formula lets an agent do: no cut of it is in progress, or the move goes beyond a bound of the cut's phase, which the detail names.
- `STAGE_OPEN_TASKS`: A task of the stage has not ended: it is neither integrated nor rejected.
- `SWEEP_MISSING`: A maintainer's fermento was not swept after the last task of the stage ended.
- `ALAMBIQUE_UNAPPROVED`: The alambique is not the text a maestro last approved: it changed by hand, or it was never approved.
- `FORMULA_UNAPPROVED`: The formula is not the text a maestro last approved: it changed, or it was never approved.
- `RECORD_UNCOMMITTED`: Some of the record's files are not committed on the record branch.
- `SIGNATURE_UNCONFIRMED`: The move an agent carries is signed by the SSH agent alone, and it gave no signature: no SSH agent is reachable (SSH_AUTH_SOCK), it does not hold the key Git signs with, or the use of the key was not confirmed.
- `RECORD_ABSENT`: There is no record here.
- `INSTALLATION_INCOMPLETE`: An apply began here and did not finish, so no other command may write until it does.
- `POLICY_ABSENT`: No policy is adopted, so there is no effective configuration and no maintainer.
- `RECORD_BROKEN`: The record is broken: its files are not one unbroken chain.
- `RECORD_DIGEST_MISMATCH`: An event file's content is not the one its name records.
- `RECORD_NONCANONICAL`: An event file is not in canonical form, so its digest cannot be trusted.
- `RECORD_FORK`: Two events stand at the same place of one stream: two clones wrote there.
- `RECORD_TRANSITION_INVALID`: An event stands where the transition table does not allow it.
- `ATTEMPT_ENDED`: The record ends an attempt that is not open.
- `RECORD_SIGNATURE_INVALID`: A person's event is not signed by the key and role the policy gives its signer.
- `RECORD_VERSION_UNKNOWN`: An event is not of a schema this version of Fabrewk knows.
- `RECORD_ID_COLLISION`: Two stages or two tasks were given the same identifier.
- `RECORD_ROLLBACK`: The record lost events it held before: a rollback.
- `MARK_INVALID`: This machine's mark of the record (local/cache/heads.json) is damaged or names an event the record does not hold there.
- `CHECK_UNKNOWN`: A verification could not run, so its result is unknown, and an unknown result is never a pass.
- `DOMAIN_NOT_IGNORED`: The product's repository does not ignore .brewstillery/, so a commit there would publish it.
- `NOT_A_REPOSITORY`: This is not the root of the repository's main working tree.
- `HEAD_DETACHED`: Git's head names no branch, so there is no record branch.
- `PRIVATE_FOLDER_PERMISSIONS`: The private folder gives access to someone other than its owner, so Fabrewk does not read it.
- `SETTINGS_INVALID`: A settings file does not read or validate.
- `LOCK_HELD`: Another Fabrewk command holds the lock of this repository's record, or another task is running: one writer and one run at a time.
- `RECORD_HEAD_MOVED`: Something wrote in the record without its lock while this command ran; this command wrote nothing.
- `RECORD_COMMIT_RACE`: The branch moved while Fabrewk committed the record; its events are written but not committed.
- `TOOL_FAILED`: An external tool failed; what it printed is kept as evidence, never shown here.
- `TOOL_MISSING`: A tool this needs is not on this machine.

## The program alone

- `fabrewk --help`: Shows this help.
- `fabrewk --version`: Shows Fabrewk's version.

Documents with --json: `fabrewk.refused/1`, `fabrewk.usage/1`, `fabrewk.internal/1`, `fabrewk.version/1`

Compact form (--compact), each line's tag and fields; a field written as a dot is the entry itself, and a field through * a list:

- `fabrewk.refused/1` `refused`: code path detail run
- `fabrewk.usage/1` `usage`: message run
- `fabrewk.internal/1` `internal`: path

## Exit statuses

- `0`: done.
- `1`: refused: a code was printed, with its reason and next step; a refusal after the command's events were written says what it left.
- `2`: usage error: the command line was not accepted.
- `3`: the check found a problem.
- `4`: the run stopped and waits for a person: the task is halted.
- `10`: the extension does not support the protocol of this version of Fabrewk.
- `70`: internal error.
