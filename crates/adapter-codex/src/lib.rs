//! The Codex adapter (ring `ToolAdapter`; part 9d): how Codex is detected, confined, launched per role, preflighted
//! and read. The release is the directory its installer keeps per version under `releases/`, holding the executable in
//! `bin/` and its helpers beside it. The tool runs headless (`exec`), with its discovery and its extras off as far as
//! its options allow, its own sandbox for every command the model runs under a permission profile of its role, with no
//! network and its credential's folder unreadable; its stream is read by one grammar, which the audit of a reviewer's
//! examinations shares. Its machine rule (6.38): it is never launched where another repository lies.

use fabrewk_core::adapter::{self, Adapter, Global, Launch, Loads, Own, Report, Role, pretty, shell_line};
use fabrewk_core::detect::Program;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

mod stream;

pub use stream::{count, words};

/// The adapter, as the binary wires it.
pub const ADAPTER: Adapter = Adapter {
    program: Program {
        adapter: Some("codex"),
        executable: "codex",
        version: &["--version"],
        tokens: true,
        skills: &[".codex/skills", ".agents/skills"],
    },
    provider: "openai",
    // Set for the commands it runs: its sandbox's (read from `codex-cli` 0.166.0's binary; the second seen inside it)
    // and its thread's, seen inside it whatever its network.
    markers: &["CODEX_SANDBOX", "CODEX_SANDBOX_NETWORK_DISABLED", "CODEX_THREAD_ID"],
    protected: &["AGENTS.md", ".codex", ".agents"],
    residual: &["tool-credential", "audit-limit", "tool-flags", "project-trust"],
    machine: &[".git"],
    credential: ".codex/auth.json",
    expiry,
    env: &[],
    release,
    command,
    preflight,
    read,
    project_skills: ".agents/skills",
    project_agents: None,
    owned: &[".codex/config.toml", ".codex/hooks.json"],
    loads,
    own,
    // Codex's agents are not a phase's subagents yet: the frame is Claude Code's (formula 1g point 8).
    agents: |_| Vec::new(),
};

/// What Codex loads from its user's files (formula 1g point 4), by name: the MCP servers, plugins and agents of
/// `~/.codex/config.toml`, its hooks and those of `~/.codex/hooks.json`, the agents of `~/.codex/agents/`; and, as
/// contradicting base rule 6, no approval with no sandbox.
fn own(home: &Path, _root: &Path) -> Option<Vec<Own>> {
    let config = adapter::user_file(home, ".codex/config.toml")?;
    let hooks = adapter::user_file(home, ".codex/hooks.json")?;
    let hooks = if hooks.is_empty() { serde_json::json!({}) } else { adapter::json(&hooks)? };
    let names = |path: &[&str]| adapter::toml_at(&config, path).0;
    let named = |kind, names: Vec<String>| names.into_iter().map(move |name| Own { kind, name, contradicts: None });
    let mut out: Vec<Own> = named("mcp", names(&["mcp_servers"])).chain(named("plugin", names(&["plugins"]))).collect();
    let file_hooks = hooks["hooks"].as_object().into_iter().flatten().map(|(k, _)| k.clone()).collect();
    out.extend(named("hook", names(&["hooks"])).chain(named("hook", file_hooks)));
    out.extend(
        named("agent", names(&["agents"])).chain(named("agent", adapter::stems(&home.join(".codex/agents"), "toml"))),
    );
    let value = |key: &str| adapter::toml_at(&config, &[key]).1;
    if value("approval_policy").as_deref() == Some("never")
        && value("sandbox_mode").as_deref() == Some("danger-full-access")
    {
        out.push(Own { kind: "setting", name: "approval_policy".into(), contradicts: Some("bypass") });
    }
    Some(out)
}

/// The hook events Codex's documentation lists (`learn.chatgpt.com/docs/hooks`, read 2026-11-27).
const EVENTS: &[&str] = &[
    "SessionStart",
    "SessionEnd",
    "PreToolUse",
    "PermissionRequest",
    "PostToolUse",
    "UserPromptSubmit",
    "Stop",
    "SubagentStart",
    "SubagentStop",
    "PreModelRequest",
    "PostModelRequest",
    "PreCompact",
    "PostCompact",
    "Interrupt",
];

/// A TOML basic string: JSON's escapes, which TOML reads alike, and the one control character JSON leaves bare.
fn toml_string(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_default().replace('\u{7f}', "\\u007F")
}

/// The project's MCP servers in `.codex/config.toml`, each by its command or, remote, by its URL; its hooks in
/// `.codex/hooks.json`, each command a shell line (formula 1g point 3). Codex reads a project's `.codex/` only once the
/// person trusts the project, and asks them to review each hook; a hook whose event it does not have is one it cannot
/// load.
fn loads(globals: &[Global]) -> Loads {
    let (mut out, mut config, mut hooks) = (Loads::default(), String::new(), serde_json::Map::new());
    for g in globals {
        match (g.kind.as_str(), g.event.as_deref()) {
            ("mcp", _) => {
                config += &format!("[mcp_servers.{}]\n", g.name);
                config += &match &g.url {
                    Some(url) => format!("url = {}\n\n", toml_string(url)),
                    None => {
                        let args: Vec<String> = g.command[1..].iter().map(|a| toml_string(a)).collect();
                        format!("command = {}\nargs = [{}]\n\n", toml_string(&g.command[0]), args.join(", "))
                    }
                };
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
    if !config.is_empty() {
        out.files
            .push((".codex/config.toml".into(), config.trim_end().as_bytes().iter().chain(b"\n").copied().collect()));
    }
    if !hooks.is_empty() {
        out.files.push((".codex/hooks.json".into(), pretty(&serde_json::json!({"hooks": hooks}))));
    }
    out
}

/// How long Codex keeps a ChatGPT login before it renews it, rewriting its credential: about eight days, by its
/// documentation (D-081).
const RENEWAL: u64 = 8 * 86_400;

/// When Codex would renew its login: its `last_refresh` and [`RENEWAL`] (D-081). Only that field is read.
fn expiry(bytes: &[u8]) -> Option<u64> {
    let auth = fabrewk_core::adapter::json(std::str::from_utf8(bytes).ok()?)?;
    fabrewk_core::record::seconds_of(auth.get("last_refresh")?.as_str()?)?.checked_add(RENEWAL)
}

/// The release that holds `bin/codex`: its installer keeps one directory per version under `releases/`, with the
/// helpers its sandbox and its searches use beside `bin/`; an executable anywhere else has no release this adapter can
/// tell, so none is bound.
fn release(exe: &Path) -> Option<PathBuf> {
    let bin = exe.parent().filter(|d| d.file_name().is_some_and(|n| n == "bin"))?;
    let release = bin.parent()?;
    release.parent().filter(|d| d.file_name().is_some_and(|n| n == "releases"))?;
    Some(release.to_path_buf())
}

/// The permission profile of each role for the model's commands, under the tool's own sandbox: a builder writes its
/// copy, a reviewer nothing; neither has network, and neither reads the folder of the credential (3.6).
pub fn profile(role: Role) -> [&'static str; 8] {
    let extends = match role {
        Role::Build => r#"permissions.fabrewk.extends=":workspace""#,
        Role::Review => r#"permissions.fabrewk.extends=":read-only""#,
    };
    [
        "-c",
        extends,
        "-c",
        r#"permissions.fabrewk.filesystem={"/home/agent/.codex"="none"}"#,
        "-c",
        "permissions.fabrewk.network.enabled=false",
        "-c",
        r#"default_permissions="fabrewk""#,
    ]
}

/// What every launch turns off: approvals, which a headless run cannot ask; the instruction files, skills, rules and
/// user settings it would discover; the web; its updates, analytics, feedback, telemetry and history; and the features
/// that reach beyond the copy (REQ-SEC-6, T-22).
pub const SETTINGS: [&str; 33] = [
    r#"approval_policy="never""#,
    "project_doc_max_bytes=0",
    "skills.include_instructions=false",
    "skills.bundled.enabled=false",
    r#"web_search="disabled""#,
    "check_for_update_on_startup=false",
    "analytics.enabled=false",
    "feedback.enabled=false",
    r#"otel.exporter="none""#,
    r#"otel.metrics_exporter="none""#,
    r#"history.persistence="none""#,
    r#"cli_auth_credentials_store="file""#,
    "memories.use_memories=false",
    "memories.generate_memories=false",
    "features.hooks=false",
    "features.plugins=false",
    "features.remote_plugin=false",
    "features.plugin_discovery_prefetch=false",
    "features.apps=false",
    "features.memories=false",
    "features.image_generation=false",
    // Its own reading of an image by path, outside the sandbox of the model's commands.
    "features.view_image=false",
    "features.browser_use=false",
    "features.computer_use=false",
    "features.goals=false",
    "features.tool_suggest=false",
    "features.skill_search=false",
    "features.skill_mcp_dependency_install=false",
    "features.shell_snapshot=false",
    // Every command runs to its end in one call: none left running for a later one (P9C-8).
    "features.unified_exec=false",
    "features.daemon_auto_start=false",
    "features.workspace_dependencies=false",
    // A run that cannot reach its provider ends, rather than retrying until its limit.
    "features.unbounded_connection_retries=false",
];

fn command(exe: &Path, launch: &Launch) -> Vec<OsString> {
    let mut argv: Vec<OsString> = vec![exe.into()];
    argv.extend(
        [
            "exec",
            "--json",
            "--color",
            "never",
            "--strict-config",
            "--skip-git-repo-check",
            "--ephemeral",
            "--ignore-user-config",
            "--ignore-rules",
            "--cd",
            "/work",
        ]
        .map(OsString::from),
    );
    argv.extend(profile(launch.role).map(OsString::from));
    argv.extend(SETTINGS.iter().flat_map(|s| ["-c", s]).map(OsString::from));
    argv.extend(["--model", launch.model, "-c"].map(OsString::from));
    argv.push(format!("model_reasoning_effort=\"{}\"", launch.effort).into());
    argv.extend(["--output-schema", adapter::SCHEMA, "--", launch.packet].map(OsString::from));
    argv
}

/// The preflight's commands: the tool's version; and its own sandbox under each role's profile, the builder's creating
/// a temporary file in the copy and in its `/tmp`, the reviewer's failing to write in the copy.
fn preflight(exe: &Path) -> Vec<Vec<OsString>> {
    let sandbox = |role: Role, script: &str| {
        let mut argv: Vec<OsString> = vec![exe.into(), "sandbox".into()];
        argv.extend(profile(role).map(OsString::from));
        argv.extend(["-P", "fabrewk", "-C", "/work", "--", "/bin/sh", "-c", script].map(OsString::from));
        argv
    };
    let writes = "f=$(mktemp -p /work) && test -f \"$f\" && rm \"$f\" && g=$(mktemp) && rm \"$g\"";
    // Only the copy's being read-only passes, never a failure of something else (a redirection, a missing program).
    let reads = "test -r /work/. && o=$(touch /work/.fabrewk-preflight 2>&1); case $o in *'Read-only file system'*) \
        exit 0;; esac; exit 1";
    vec![vec![exe.into(), "--version".into()], sandbox(Role::Build, writes), sandbox(Role::Review, reads)]
}

fn read(out: &[u8]) -> Report {
    stream::read(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hook(event: &str) -> Global {
        Global {
            name: format!("on-{event}"),
            kind: "hook".into(),
            command: vec!["cargo".into(), "fmt".into()],
            url: None,
            event: Some(event.into()),
            matcher: None,
        }
    }

    #[test]
    fn a_hook_is_written_only_for_an_event_codex_has() {
        let out = loads(&[hook("Stop"), hook("AfterEverything")]);
        assert_eq!(out.cannot, [("on-AfterEverything".to_owned(), "event")]);
        let (path, bytes) = out.files.first().unwrap();
        assert_eq!(path, ".codex/hooks.json");
        let doc: serde_json::Value = serde_json::from_slice(bytes).unwrap();
        let hook = serde_json::json!({"type": "command", "command": "cargo fmt"});
        assert_eq!(doc, serde_json::json!({"hooks": {"Stop": [{"matcher": "", "hooks": [hook]}]}}));
    }

    #[test]
    fn only_no_approval_with_no_sandbox_contradicts_the_rules() {
        let home = std::env::temp_dir().join(format!("fabrewk-codex-own-{}", std::process::id()));
        std::fs::create_dir_all(home.join(".codex")).unwrap();
        let bypass = |config: &str| {
            std::fs::write(home.join(".codex/config.toml"), config).unwrap();
            own(&home, &home).unwrap().iter().any(|o| o.contradicts == Some("bypass"))
        };
        assert!(bypass("approval_policy = \"never\"\nsandbox_mode = \"danger-full-access\"\n"));
        assert!(!bypass("approval_policy = \"never\"\nsandbox_mode = \"workspace-write\"\n"));
        assert!(!bypass("approval_policy = \"on-request\"\nsandbox_mode = \"danger-full-access\"\n"));
        std::fs::remove_dir_all(&home).unwrap();
    }
}
