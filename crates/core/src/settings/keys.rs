//! Every settings key, declared once (REQ-SET-2; core-specification section 8): its path (`*` stands for one name),
//! type, the levels allowed to set it, its default, its direction and its description.

use super::Def::{Absent, From, Lit, Required};
use super::Dir::{Narrows, Neutral, Widens};
use super::Level::{Machine, Personal, Project, Stage, Task};
use super::Type::{Alias, Bool, Command, Enum, Int, Ordered, Path, SignerKey, Str, Strs, Tag, Tags};
use super::{Def, Dir, Key, Level, Type};

const P: &[Level] = &[Project];
const PST: &[Level] = &[Project, Stage, Task];
const ME: &[Level] = &[Personal];
const M: &[Level] = &[Machine];

const fn k(path: &'static str, ty: Type, levels: &'static [Level], default: Def, dir: Dir, about: &'static str) -> Key {
    Key { path, ty, levels, default, dir, about }
}

/// The keys of the first core. A key not listed here is refused in every file (`SETTINGS_INVALID`).
pub const KEYS: &[Key] = &[
    k("project.name", Str, P, Required, Neutral, "The project's name"),
    k("maintainers.*.role", Enum(&["maestro", "supervisor", "contributor"]), P, Required, Widens, "The role"),
    k("maintainers.*.key", SignerKey, P, Required, Widens, "The signing key, as allowed signers write it"),
    k("maintainers.*.hostAccount", Str, P, Absent, Neutral, "Account on the Git host"),
    k("maintainers.*.area", Strs, P, Absent, Widens, "A supervisor's area; absent, the whole project"),
    k("languages.canonicalDocumentationLanguage", Tag, P, Lit("\"en\""), Neutral, "Technical files"),
    k(
        "languages.documentationLanguages",
        Tags,
        P,
        From("languages.canonicalDocumentationLanguage"),
        Neutral,
        "Publication languages of the documentation",
    ),
    k("languages.codeLanguage", Tag, P, From("languages.canonicalDocumentationLanguage"), Neutral, "Code"),
    k("languages.evidenceLanguage", Tag, P, From("languages.canonicalDocumentationLanguage"), Neutral, "Evidence"),
    k(
        "languages.delegationLanguage",
        Tag,
        P,
        From("languages.canonicalDocumentationLanguage"),
        Neutral,
        "Packets delegated to agents",
    ),
    k(
        "languages.agentInteraction",
        Tag,
        ME,
        From("languages.canonicalDocumentationLanguage"),
        Neutral,
        "Agents' answers to this maintainer",
    ),
    k("languages.interfaceLanguage", Tag, ME, From("languages.agentInteraction"), Neutral, "Fabrewk's messages"),
    k("maintainer.alias", Alias, ME, Required, Neutral, "This file's maintainer"),
    k("environment.shell", Enum(&["fish", "sh", "bash", "zsh"]), ME, Lit("\"sh\""), Neutral, "The person's shell"),
    k("tools.*.adapter", Enum(&["claude-code", "codex"]), P, Required, Widens, "Which module drives the tool"),
    k("tools.*.providers", Strs, P, Required, Widens, "Providers the tool may use"),
    k("tools.*.path", Path, M, Absent, Neutral, "Where the tool is, when detection cannot find it"),
    // This machine's limits, which a skill's method reads through `config` (formula 1g point 6): data, granting nothing.
    // What detection cannot find of this machine (formula 1h point 3): each a key with its own form. A heavy run's
    // limits are derived from what is detected (crate::host); one declared here can only lower them.
    k("host.scope", Command, M, Absent, Neutral, "What every heavy run is wrapped in; {memoryMegabytes} is its memory"),
    k("host.environment", Strs, M, Absent, Neutral, "Variables a build runs with"),
    k("host.reads", Strs, M, Absent, Neutral, "Where a folder a check reads is, as <folder>=<path>"),
    k("host.cleanup.*.command", Command, M, Required, Neutral, "A routine that frees disk on this machine"),
    k("host.cleanup.*.by", Enum(&["agent", "maestro"]), M, Required, Neutral, "Who runs it"),
    k("host.runs.*.memoryMegabytes", Int, M, Absent, Narrows, "Memory a heavy run of this kind may take"),
    k("host.runs.*.jobs", Int, M, Absent, Narrows, "Build jobs it may use"),
    k("host.runs.*.parallel", Int, M, Absent, Narrows, "How many of its kind run at once"),
    k("host.runs.*.minutes", Int, M, Absent, Narrows, "Its time limit"),
    k("host.runs.*.testSeconds", Int, M, Absent, Narrows, "The time limit of each test it runs"),
    k("host.runs.*.buildSeconds", Int, M, Absent, Narrows, "The time limit of each build it makes"),
    k("host.runs.*.processMegabytes", Int, M, Absent, Narrows, "Memory each of its processes may map"),
    k("providers.*.allowed", Bool, P, Lit("false"), Widens, "Whether code may be sent to it"),
    k("models.*.provider", Str, P, Required, Widens, "The model's provider"),
    k("models.*.id", Str, P, Required, Widens, "The provider's name for the model"),
    k("models.*.efforts", Strs, P, Required, Widens, "The model's efforts"),
    k("profiles.*.kind", Enum(&["build", "review", "sweep", "document"]), P, Required, Neutral, "Task kind"),
    k("profiles.*.tool", Str, PST, Required, Widens, "A tool of the catalogue"),
    k("profiles.*.model", Str, PST, Required, Widens, "A model of the catalogue"),
    k("profiles.*.effort", Str, PST, Required, Widens, "One of the model's efforts"),
    k("profiles.*.checks", Strs, PST, Lit("[]"), Narrows, "Checks run"),
    k("profiles.*.requiredTools", Strs, PST, Lit("[]"), Narrows, "Tools verified at start"),
    k("profiles.*.rounds", Int, PST, From("limits.rounds"), Widens, "Review rounds"),
    k("profiles.*.dispatches", Int, PST, From("limits.dispatches"), Widens, "Dispatches"),
    k("profiles.*.minutes", Int, PST, From("limits.minutes"), Widens, "Minutes"),
    k("profiles.*.tokens", Int, PST, Absent, Widens, "Tokens; absent, unlimited"),
    k("limits.rounds", Int, PST, Lit("3"), Widens, "Default review rounds"),
    k("limits.dispatches", Int, PST, Lit("6"), Widens, "Default dispatches"),
    k("limits.minutes", Int, PST, Lit("120"), Widens, "Default minutes"),
    k("limits.freeDiskMegabytes", Int, P, Lit("2048"), Narrows, "Free space needed before a copy"),
    k("checks.*.command", Command, P, Required, Neutral, "The command, without a shell"),
    k("checks.*.network", Bool, P, Lit("false"), Widens, "Whether the check has network"),
    k("checks.*.minutes", Int, P, Lit("30"), Widens, "The check's time limit"),
    k("checks.*.tools", Strs, P, Lit("[]"), Neutral, "Tools the check needs"),
    k("checks.*.reads", Strs, P, Lit("[]"), Widens, "Folders of the home the check reads, read-only"),
    k(
        "review.differentProvider",
        Ordered(&["off", "prefer", "require"]),
        PST,
        Lit("\"prefer\""),
        Narrows,
        "Review by another provider",
    ),
    k(
        "gate.protectedPaths",
        Strs,
        PST,
        Lit("[\"Cargo.toml\", \"Cargo.lock\", \".github/\"]"),
        Narrows,
        "Paths no task may touch",
    ),
    k(
        "gate.protectedNames",
        Strs,
        PST,
        Lit(
            "[\".gitattributes\", \".gitmodules\", \"CLAUDE.md\", \".claude\", \".mcp.json\", \"AGENTS.md\", \".codex\", \".agents\"]",
        ),
        Narrows,
        "Names protected at any depth",
    ),
    k("git.signOff", Bool, P, Lit("false"), Neutral, "Sign-off on Fabrewk's commits"),
    // The project's global extensions besides its skills (formula 1g point 1): each pinned to the version a maestro
    // approved, with what a machine needs for it by name only; none holds a credential or a machine's data.
    k(
        "globals.*.kind",
        Enum(&["mcp", "plugin", "hook", "install", "subagents", "other"]),
        P,
        Required,
        Widens,
        "Its kind",
    ),
    k("globals.*.source", Str, P, Required, Widens, "Where it comes from"),
    k("globals.*.version", Str, P, Required, Widens, "The version a maestro approved"),
    k("globals.*.tools", Strs, P, Required, Widens, "The tools that load it"),
    k("globals.*.needs", Strs, P, Lit("[]"), Neutral, "What a machine needs for it, by name"),
    k("globals.*.command", Command, P, Absent, Widens, "What the tool runs"),
    k("globals.*.url", Str, P, Absent, Widens, "Where the tool reaches it"),
    k("globals.*.event", Str, P, Absent, Widens, "A hook's event"),
    k("globals.*.matcher", Str, P, Absent, Widens, "What a hook's event matches"),
    // The frame of a phase's subagents (formula 1g point 8): what each may hold, as the tool names it.
    k("globals.*.allow", Strs, P, Absent, Widens, "The tools a phase's subagent may use"),
    k("globals.*.models", Strs, P, Absent, Widens, "The models a phase's subagent may name"),
    k("globals.*.modes", Strs, P, Absent, Widens, "The permission modes a phase's subagent may name"),
    k("globals.*.parallel", Int, P, Absent, Widens, "How many of a phase's subagents run at once"),
    k("extensions.*.digest", Str, P, Absent, Neutral, "The extension's digest"),
    k("extensions.*.network", Bool, P, Lit("false"), Widens, "Whether the extension has network"),
    k("extensions.*.minutes", Int, P, Lit("30"), Widens, "The extension's time limit"),
];

/// Keys of the machine's file that no longer hold (formula 1h point 3): read as nothing, and reported by `check` with
/// what each becomes, until Fabrewk writes the file again.
pub const RETIRED: &[&str] = &["host.notes", "host.memoryMegabytes", "host.jobs"];
