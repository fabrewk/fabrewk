MAESTRO:

1. Extensiones globales y del equipo. Al analizar el alambique y la fórmula de un proyecto, los agentes me proponen qué extensiones del arnés le convienen como globales: skills, servidores MCP, plugins, hooks y cualquier otra que las herramientas carguen. Las que yo apruebe viajan a los remotos con el proyecto, para que un equipo que lo reciba se acople a ellas de inmediato, sin pasos manuales, en la herramienta que use. Después, cada equipo decide si su plataforma se beneficia de otras propias; esas son solo de ese equipo y no viajan. Lo que una extensión necesita para funcionar en un equipo, como credenciales, tokens, rutas o límites de su hardware, nunca viaja con ella: cada equipo lo pone por su cuenta. Las extensiones que hoy mezclan el método con datos de esta máquina se separan en esas dos partes.


AGENTE:

## Respuesta del integrador

**1. Extensiones globales, que viajan con el proyecto, y extensiones del equipo, que no viajan: lo que sigue a su aprobación en el alambique**

Tu idea ya está en el alambique: aprobaste como las redacté la estructura del repositorio, las extensiones controladas y la carpeta privada de cada equipo. Para construirla faltaban dos piezas, y van como propuestas. La regla R1 del proyecto, que hoy solo deja fuera del dominio AGENTS.md y CLAUDE.md, admite además los archivos con que cada herramienta carga las extensiones globales que apruebes, escritos por Fabrewk y nunca a mano, sin credenciales ni datos de ningún equipo. La fórmula gana una subfase propia, la 1g, que construye las extensiones globales y las del equipo y parte verify-part y codex-review: su método queda como skill global y los datos de esta máquina (memoria, núcleos, topes, rutas y toolchain) pasan a su carpeta privada, que Fabrewk lee para decirle al agente sus límites sin que el agente la abra. Ahí precisé dos cosas que el alambique deja al diseño: las skills globales siguen en su carpeta del dominio y las demás extensiones se declaran en el settings del proyecto; y, como ningún agente edita ese settings, la propuesta de una extensión se registra como una edición del alambique y aprobarla la escribe y la adopta en un solo movimiento tuyo. La subfase de los checks de Rust y los perfiles pasa a ser la 1h, y la versión 0.3.0 sale al cerrarla. Va una tercera propuesta que no nace de esta idea sino de la fórmula: la subfase en curso, el fermento como extensión del chat, abre con la edición del punto del alambique que fija las dos partes del fermento, para que sean los encabezados «Maestro [input]» y «Agente [output]» en vez de las líneas de hoy. Queda ligada a esta idea solo porque Fabrewk, hasta que esa subfase lo cambie, ata cada propuesta a un punto de tu fermento, y este es el único. Las tres se aprueban o se descartan por separado, desde el chat.

Destino: La regla R1 del proyecto y la fórmula, una propuesta cada una; la tercera, para el punto 6.7 del alambique, la pide la fórmula.

### Propuestas para un maestro

**Punto 1: una propuesta para la fórmula**

Lo que cambia:

La fórmula, su texto completo:

```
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
- **Who.** The integrator is Claude Code (Opus 5.5, effort high). The reviewer is Codex (GPT-6.1 Sol, effort high),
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
fermento converted with its input unchanged.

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

Criterion: a test renders every printed command and parses it in sh and fish; the sizes measured; the README shows no
Fabrewk command but the installation's, and the onboarding instructions Fabrewk prints name only commands that exist and
leave every person's move to the maestro.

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
   such as trusting a folder, and says when a tool cannot load one. `check` reports such a file missing, changed by
   hand, or not written by Fabrewk.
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

Criterion: in a published fixture, a skill, an MCP server and a hook proposed, approved and adopted, the files each
tool loads them from written, and a clean clone in which Claude Code and Codex find them with nothing set up by hand;
such a file changed by hand, one missing and one foreign reported; a machine's extension that bears a global's name
warned about and left as it was; a need missing reported, and a token in the private folder never printed;
`verify-part` and `codex-review` holding no figure of this machine and run on it with the limits `config` shows; this
repository's global extensions approved and adopted.

### 1h. Checks that build Rust, and the profiles

1. A confined check can build and test this workspace with no network, its dependencies available read-only.
2. The project file declares the build and review profiles the phases name; the maestro adopts it (a signed move).

Criterion: `cargo test` of this workspace passes as a confined check on this machine; `fabrewk config` shows both
profiles from the adopted policy.

At 1h's cut, 0.3.0 is released and installed in this repository, as 0.2.0 was.

## Phase 2: the pilot, Fabrewk builds itself

Fabrewk dispatches its own work under this formula (alambique 6.48, 6.53; `bootstrap/plan.md` row 12).

1. The pilot's specification is an edit of this formula, approved before the phase starts: budget, hidden criteria,
   the six provoked refusals and the measures of both arms.
2. Tasks dispatched by Fabrewk, each built and reviewed by its profiles: the three defects of the stage already
   proposed (the import's entry block in the canonical documentation language; a clear refusal for a signing key
   protected by a passphrase; the evidence `ssh-keygen` never keeps), the import's remaining frictions, and
   `run <stage>` as section 5 of the specification states it (D-111 point 5).
3. Accepted as above; the external oracles hold for every accepted task: tests in a clean clone, the past-defect
   cases, Codex launched outside Fabrewk on the integrated commit, and the maestro's audit at each cut.
4. The pilot's report compares both arms by the same measures and names what is not comparable.

## Phase 3: production and the first outside project

If the pilot passes: production declared by the maestro and its release; TickBrew adopted as the first outside
project when its alambique, written by XEL, settles (`bootstrap/plan.md` row 13). If not: a diagnosis, corrections
and a new attempt with its own budget (6.48).

```

Aprobarla hace de este texto la fórmula que siguen los agentes, lo que autoriza el trabajo dentro de sus límites, y registra la decisión del maestro con sus palabras y su firma. Para aprobarla, un maestro corre el primero de estos comandos; para descartarla, el segundo. Cada uno le pide sus palabras.

    fabrewk approve p-3d868288
    fabrewk discard p-3d868288

**Punto 1: una propuesta para las reglas del proyecto**

Lo que cambia:

La regla R1, con este texto:

```
**Domain of this repository.** Fabrewk's own code is the product and lives at the root, outside `.brewstillery/`: a Cargo workspace with one crate per ring under `crates/`, development tools under `tools/`, the licence files and a root `.gitignore` holding `/target` (D-041); and the product's own files, `install.sh`, `README.md`, `README.es-MX.md` and the manuals in `docs/en/` and `docs/es-MX/` (D-097). Besides these, only the files the tools require stand outside the domain: the entry files `AGENTS.md` and `CLAUDE.md` and, in the place each tool requires, the files with which it loads the global extensions a maestro approved (alambique section 2 and 6.38). Fabrewk writes those from the domain and no one edits them by hand; none holds a credential or a machine's data.
```

Aprobarla cambia las reglas del proyecto como se muestra, regenera RULES.md, y registra la decisión del maestro con sus palabras y su firma. Para aprobarla, un maestro corre el primero de estos comandos; para descartarla, el segundo. Cada uno le pide sus palabras.

    fabrewk approve p-971785db
    fabrewk discard p-971785db

**Punto 1: una propuesta para el alambique**

Lo que cambia:

El punto 6.7, reemplazado completo:

```
**6.7. Alambique y fermentos sin configuración incrustada:** Alambique y fermentos son Markdown libre, sin settings, frontmatter ni bloques de configuración que interfieran con su lectura. El fermento lo escriben y lo leen el maestro y el agente, cada uno solo en su parte: el maestro debajo del encabezado `## Maestro [input]` y el agente debajo del encabezado `## Agente [output]`, como los escribe el idioma de interacción del mantenedor (en inglés, `## Agent [output]`), cada uno solo en su línea y una sola vez fuera de los bloques de código, con instrucciones reducidas a lo indispensable. El mecanismo no confunde ejemplos o contenido Markdown con esos encabezados; si la separación es ambigua, se detiene sin sobrescribir nada. El alambique no tiene zona de respuestas (6.8).
```

Aprobarla pone este texto en el alambique en lugar de lo que reemplaza, y registra la decisión del maestro con sus palabras y su firma. Para aprobarla, un maestro corre el primero de estos comandos; para descartarla, el segundo. Cada uno le pide sus palabras.

    fabrewk approve p-f0d08c00
    fabrewk discard p-f0d08c00

### Skills que las herramientas cargan desde fuera del proyecto

Fabrewk solo lista sus nombres y no toca ninguna; conservarlas o quitarlas lo decide el dueño del equipo.

- claude: synced
- codex: ninguna
