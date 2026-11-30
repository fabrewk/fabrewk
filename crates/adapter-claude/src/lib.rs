//! The Claude Code adapter (ring `ToolAdapter`; part 9c): how Claude Code is detected, confined, launched per role,
//! preflighted and read. The release is the directory that holds the executable as it resolves. The tool runs headless
//! with its discovery off as far as its flags allow, its own sandbox required for every command the model runs, with
//! no network for those commands, and the permissions of its role; its stream is read by one grammar, which the audit
//! of a reviewer's examinations shares.

use fabrewk_core::adapter::{
    Adapter, Agent, Global, Launch, Loads, Own, Report, Role, pretty, shell_line, stems, user_file,
};
use fabrewk_core::detect::Program;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

mod stream;

pub use fabrewk_core::adapter::segments;

/// The adapter, as the binary wires it.
pub const ADAPTER: Adapter = Adapter {
    program: Program {
        adapter: Some("claude-code"),
        executable: "claude",
        version: &["--version"],
        tokens: true,
        skills: &[".claude/skills"],
    },
    provider: "anthropic",
    markers: &["CLAUDECODE"],
    protected: &["CLAUDE.md", ".claude", ".mcp.json"],
    residual: &["tool-credential", "audit-limit", "tool-flags", "mcp-approval", "subagent-bounds"],
    machine: &[".git"],
    credential: ".claude/.credentials.json",
    expiry,
    env: &ENV,
    release,
    command,
    preflight,
    read,
    project_skills: ".claude/skills",
    project_agents: Some(".claude/agents"),
    owned: &[".mcp.json", ".claude/settings.json"],
    loads,
    own,
    agents,
};

/// The subagents of a folder by the name their frontmatter gives, else their file's (F1G-56).
fn agent_names(dir: &Path) -> Vec<String> {
    let named = |stem: String| {
        // Never opened unless regular and reached through no link (F1G-66); its name as a value is read (F1G-63).
        let bytes = fabrewk_core::adapter::regular(dir, &format!("{stem}.md")).unwrap_or_default();
        let front = frontmatter(&bytes).unwrap_or_default();
        let name = front
            .lines()
            .find_map(|l| l.strip_prefix("name:"))
            .map(|n| comment_off(n).trim().trim_matches(['"', '\'']).to_owned());
        name.filter(|n| !n.is_empty()).unwrap_or(stem)
    };
    stems(dir, "md").into_iter().map(named).collect()
}

/// A file's frontmatter: the lines between a first line `---` and the next line that is `---` alone, line ends and a
/// byte order mark aside (F1G-62).
fn frontmatter(bytes: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(bytes).replace("\r\n", "\n");
    let mut lines =
        text.strip_prefix('\u{feff}').unwrap_or(&text).lines().map(str::to_owned).collect::<Vec<_>>().into_iter();
    (lines.next()? == "---").then_some(())?;
    let body: Vec<String> = lines.by_ref().take_while(|l| l != "---").collect();
    Some(body.join("\n"))
}

/// A value without a comment that follows a space or a tab.
fn comment_off(s: &str) -> String {
    s.split([' ', '\t']).take_while(|w| !w.starts_with('#')).collect::<Vec<_>>().join(" ")
}

/// Adds `word` to `key`'s values, the field opened if it is not yet.
fn fields_push(fields: &mut Vec<(String, Vec<String>)>, key: &str, word: &str) {
    match fields.iter_mut().find(|f| f.0 == key) {
        Some(f) => f.1.push(word.to_owned()),
        None => fields.push((key.to_owned(), vec![word.to_owned()])),
    }
}

/// The fields a subagent's frontmatter may hold (`code.claude.com/docs/en/sub-agents`, read 2026-11-27).
const AGENT_FIELDS: &[&str] = &[
    "name",
    "description",
    "tools",
    "disallowedTools",
    "model",
    "permissionMode",
    "maxTurns",
    "autoCompactWindow",
    "skills",
    "mcpServers",
    "hooks",
    "memory",
    "background",
    "omitClaudeMd",
    "effort",
    "isolation",
    "color",
    "initialPrompt",
    "experimental",
];

/// The phase's subagents in `.claude/agents/` (formula 1g point 8), each read from its frontmatter: a top-level
/// `key: value` line, a list as `[a, b]`, `a, b` or the `- a` lines under its key. Beyond the frame by the file alone: no
/// frontmatter or a field not in [`AGENT_FIELDS`] (`field`), servers or hooks of its own (`extension`), and the mode
/// that skips every confirmation (`bypass`).
fn agents(root: &Path) -> Vec<Agent> {
    let mut out = Vec::new();
    // A folder that cannot be listed hides nothing: it stands beyond the frame itself (F1G-67).
    let folder = root.join(".claude/agents");
    if std::fs::symlink_metadata(&folder).is_ok() && std::fs::read_dir(&folder).is_err() {
        return vec![Agent { path: ".claude/agents".into(), outside: Some("field"), ..Agent::default() }];
    }
    let mut names = stems(&folder, "md");
    names.sort();
    for name in names {
        let path = format!(".claude/agents/{name}.md");
        // Never opened unless a regular file reached through no link: anything else stands beyond the frame (F1G-58).
        let regular = fabrewk_core::adapter::regular(root, &path);
        let Some(bytes) = regular else {
            out.push(Agent { path, outside: Some("field"), ..Agent::default() });
            continue;
        };
        let front = frontmatter(&bytes);
        let (mut fields, mut unread): (Vec<(String, Vec<String>)>, bool) = (Vec::new(), false);
        // Only the values of the fields the frame bounds are read, each a list of plain words; any other form of theirs
        // is beyond the frame (F1G-13, F1G-44, F1G-55, F1G-60). Of every other field only its name counts, so its value
        // may be any text; a comment, after a space or a tab or on a line of its own, is no part of anything (F1G-24).
        // A plain word: no anchor, alias or tag at its start (F1G-61).
        let plain = |w: &str| {
            !w.is_empty()
                && !w.starts_with(['*', '&', '!'])
                && w.chars().all(|c| c.is_ascii_alphanumeric() || "_-.*():/".contains(c))
        };
        let strip = |s: &str| s.split([' ', '\t']).take_while(|w| !w.starts_with('#')).collect::<Vec<_>>().join(" ");
        let bounded = |k: &str| ["tools", "disallowedTools", "model", "permissionMode", "skills"].contains(&k);
        for line in front.as_deref().unwrap_or_default().lines() {
            let t = line.trim();
            if t.is_empty() || t.starts_with('#') {
                continue;
            }
            if line.starts_with([' ', '\t', '-']) {
                let Some(last) = fields.last_mut().filter(|f| bounded(&f.0)) else { continue };
                match t.strip_prefix("- ").map(strip) {
                    Some(item) if plain(item.trim()) => last.1.push(item.trim().to_owned()),
                    _ => unread = true,
                }
                continue;
            }
            let Some((key, value)) = line.split_once(':').filter(|(k, _)| plain(k.trim())) else {
                unread = true;
                continue;
            };
            let (key, value) = (key.trim().to_owned(), strip(value));
            if bounded(&key) {
                let v = value.trim();
                let inner = v.strip_prefix('[').map(|i| {
                    i.strip_suffix(']').unwrap_or_else(|| {
                        unread = true;
                        i
                    })
                });
                // No empty item, and one value for a field of one (F1G-61).
                let words: Vec<&str> = inner.unwrap_or(v).split(',').map(str::trim).collect();
                let single = key == "model" || key == "permissionMode";
                unread |= words.len() > 1 && words.iter().any(|w| w.is_empty()) || single && words.len() > 1;
                for w in words.into_iter().filter(|w| !w.is_empty()) {
                    if plain(w) { fields_push(&mut fields, &key, w) } else { unread = true }
                }
            }
            if !fields.iter().any(|f| f.0 == key) {
                fields.push((key, Vec::new()));
            }
        }
        let get = |k: &str| fields.iter().find(|f| f.0 == k).map(|f| f.1.clone()).unwrap_or_default();
        let mode = get("permissionMode").first().cloned();
        let outside = match () {
            _ if unread || front.is_none() || fields.iter().any(|f| !AGENT_FIELDS.contains(&f.0.as_str())) => {
                Some("field")
            }
            _ if fields.iter().any(|f| f.0 == "mcpServers" || f.0 == "hooks") => Some("extension"),
            _ if mode.as_deref() == Some("bypassPermissions") => Some("bypass"),
            _ => None,
        };
        let (tools, model, skills) = (get("tools"), get("model").first().cloned(), get("skills"));
        out.push(Agent { path, bytes, tools, model, mode, skills, outside });
    }
    out
}

/// What Claude Code loads from its user's files (formula 1g point 4), by name: the MCP servers of `~/.claude.json`, the
/// user's and this repository's; the hooks and plugins of `~/.claude/settings.json`; the subagents of
/// `~/.claude/agents/`; and, as contradicting base rule 6, a default mode that skips its permissions.
fn own(home: &Path, root: &Path) -> Option<Vec<Own>> {
    let read = |rel: &str| {
        user_file(home, rel)
            .map(|t| if t.is_empty() { Some(serde_json::json!({})) } else { fabrewk_core::adapter::json(&t) })
    };
    let (user, settings) = (read(".claude.json")??, read(".claude/settings.json")??);
    let keys = |v: &serde_json::Value| v.as_object().into_iter().flatten().map(|(k, _)| k.clone()).collect::<Vec<_>>();
    let mut out = Vec::new();
    let project = &user["projects"][root.to_str().unwrap_or_default()]["mcpServers"];
    let named = |kind, names: Vec<String>| names.into_iter().map(move |name| Own { kind, name, contradicts: None });
    out.extend(named("mcp", keys(&user["mcpServers"])).chain(named("mcp", keys(project))));
    out.extend(named("hook", keys(&settings["hooks"])));
    let enabled = settings["enabledPlugins"].as_object().into_iter().flatten().filter(|(_, on)| **on == true);
    out.extend(named("plugin", enabled.map(|(k, _)| k.clone()).collect()));
    out.extend(named("agent", agent_names(&home.join(".claude/agents"))));
    if settings["permissions"]["defaultMode"] == "bypassPermissions" {
        out.push(Own { kind: "setting", name: "permissions.defaultMode".into(), contradicts: Some("bypass") });
    }
    Some(out)
}

/// The hook events Claude Code's documentation lists (`code.claude.com/docs/en/hooks`, read 2026-11-27).
const EVENTS: &[&str] = &[
    "SessionStart",
    "Setup",
    "UserPromptSubmit",
    "UserPromptExpansion",
    "PreSkillShellCommand",
    "PreToolUse",
    "PermissionRequest",
    "PermissionDenied",
    "PostToolUse",
    "PostToolUseFailure",
    "PostToolBatch",
    "Notification",
    "MessageDisplay",
    "SubagentStart",
    "SubagentStop",
    "TaskCreated",
    "TaskCompleted",
    "Stop",
    "StopFailure",
    "TeammateIdle",
    "InstructionsLoaded",
    "ConfigChange",
    "CwdChanged",
    "DirectoryAdded",
    "FileChanged",
    "WorktreeCreate",
    "WorktreeRemove",
    "PreCompact",
    "PostCompact",
    "PreModelSwitch",
    "PostModelSwitch",
    "Elicitation",
    "ElicitationResult",
    "SessionEnd",
];

/// The project's MCP servers in `.mcp.json`, each by its command or, remote, by its URL; its hooks in
/// `.claude/settings.json`, each command a shell line (formula 1g point 3). Claude Code asks each person to approve the
/// servers itself; a hook whose event it does not have is one it cannot load.
fn loads(globals: &[Global]) -> Loads {
    let (mut out, mut servers, mut hooks) = (Loads::default(), serde_json::Map::new(), serde_json::Map::new());
    for g in globals {
        match (g.kind.as_str(), g.event.as_deref()) {
            ("mcp", _) => {
                let server = match &g.url {
                    Some(url) => serde_json::json!({"type": "http", "url": url}),
                    None => serde_json::json!({"command": g.command[0], "args": g.command[1..]}),
                };
                servers.insert(g.name.clone(), server);
            }
            (_, Some(event)) if EVENTS.contains(&event) => {
                let hook = serde_json::json!({"type": "command", "command": shell_line(&g.command)});
                let entry = serde_json::json!({"matcher": g.matcher.clone().unwrap_or_default(), "hooks": [hook]});
                let list = hooks.entry(event.to_owned()).or_insert_with(|| serde_json::json!([]));
                if let Some(l) = list.as_array_mut() {
                    l.push(entry);
                }
            }
            _ => out.cannot.push((g.name.clone(), "event")),
        }
    }
    if !servers.is_empty() {
        out.files.push((".mcp.json".into(), pretty(&serde_json::json!({"mcpServers": servers}))));
    }
    if !hooks.is_empty() {
        out.files.push((".claude/settings.json".into(), pretty(&serde_json::json!({"hooks": hooks}))));
    }
    out
}

/// No update, telemetry, error report or other traffic of the tool's own (REQ-SEC-6).
const ENV: [(&str, &str); 5] = [
    ("DISABLE_AUTOUPDATER", "1"),
    ("DISABLE_UPDATES", "1"),
    ("DISABLE_TELEMETRY", "1"),
    ("DISABLE_ERROR_REPORTING", "1"),
    ("CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC", "1"),
];

/// When the login expires: its OAuth token's `expiresAt`, in milliseconds since 1970 (D-079). Only that field is read.
fn expiry(bytes: &[u8]) -> Option<u64> {
    let credential = fabrewk_core::adapter::json(std::str::from_utf8(bytes).ok()?)?;
    Some(credential.get("claudeAiOauth")?.get("expiresAt")?.as_u64()? / 1000)
}

/// The directory that holds the executable: Claude Code's installer keeps one executable per version in a directory
/// named `versions`; an executable anywhere else has no release this adapter can tell, so none is bound.
fn release(exe: &Path) -> Option<PathBuf> {
    exe.parent().filter(|d| d.file_name().is_some_and(|n| n == "versions")).map(Path::to_path_buf)
}

/// The settings every launch adds (`--settings`): the tool's own sandbox on, required, with no way out of it and no
/// domain allowed, so that the model's commands run without network (3.6); the credential's folder unreadable.
pub const SETTINGS: &str = concat!(
    r#"{"sandbox":{"enabled":true,"failIfUnavailable":true,"allowUnsandboxedCommands":false,"#,
    r#""autoAllowBashIfSandboxed":true,"network":{"allowedDomains":[]},"#,
    r#""filesystem":{"denyRead":["/home/agent/.claude"]}},"#,
    r#""permissions":{"deny":["Read(//home/agent/.claude/**)","Edit(//home/agent/.claude/**)","WebFetch","WebSearch"]}}"#
);

/// The tools and the permission mode of each role: a builder edits its copy; a reviewer only reads and runs.
fn role(role: Role) -> (&'static str, &'static str) {
    match role {
        Role::Build => ("Bash,Read,Edit,Write,Glob,Grep", "acceptEdits"),
        Role::Review => ("Bash,Read,Glob,Grep", "dontAsk"),
    }
}

fn command(exe: &Path, launch: &Launch) -> Vec<OsString> {
    let (tools, mode) = role(launch.role);
    let mut argv: Vec<OsString> = vec![exe.into()];
    argv.extend(
        [
            "--print",
            "--output-format",
            "stream-json",
            "--verbose",
            "--safe-mode",
            "--restricted",
            "--strict-mcp-config",
            "--disable-slash-commands",
            "--no-session-persistence",
            "--permission-prompts",
            "none",
            "--permission-mode",
            mode,
            "--tools",
            tools,
            "--settings",
            SETTINGS,
            "--json-schema",
            launch.schema,
            "--model",
            launch.model,
            "--effort",
            launch.effort,
            "--",
            launch.packet,
        ]
        .map(OsString::from),
    );
    argv
}

/// The preflight's commands: the tool's version; the two programs its sandbox drives on Linux; and a sandbox of the
/// kind the tool makes, nested in the cell, creating a temporary file in the copy and in its own `/tmp`.
fn preflight(exe: &Path) -> Vec<Vec<OsString>> {
    let nested = "f=$(mktemp -p /work) && test -f \"$f\" && rm \"$f\" && g=$(mktemp) && rm \"$g\"";
    vec![
        vec![exe.into(), "--version".into()],
        ["/usr/bin/socat", "-V"].map(OsString::from).into(),
        [
            "/usr/bin/bwrap",
            "--unshare-all",
            "--die-with-parent",
            "--ro-bind",
            "/",
            "/",
            "--bind",
            "/work",
            "/work",
            "--tmpfs",
            "/tmp",
            "--proc",
            "/proc",
            "--",
            "/bin/sh",
            "-c",
            nested,
        ]
        .map(OsString::from)
        .into(),
    ]
}

fn read(out: &[u8]) -> Report {
    stream::read(out)
}
