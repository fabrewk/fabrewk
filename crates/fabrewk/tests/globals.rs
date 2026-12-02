//! The project's global extensions (formula 1g points 1 and 2): a skill and declarations of an MCP server and a hook,
//! each proposed from the chat with its assessment, approved by a maestro's signed move, written, committed alone and
//! adopted; a skill changed by hand reported by `check`; and the refusals that write nothing.

mod common;

use common::*;
use fabrewk_core::globals::{Files, declare, digest};
use fabrewk_core::record::sha256_hex;
use fabrewk_core::settings::{Level, parse};
use serde_json::{Value, json};
use std::fs;

const SAY: &str = "Lo apruebo: es la extensión que pedí.";
const AGENT: &str = r#"{"tool": "claude-code", "provider": "anthropic", "model": "claude-opus-5-5"}"#;

fn assessment() -> Value {
    json!({"permissions": "Reads the repository; runs no command.", "provenance": "Written for this project, MIT-0.",
           "version": "1.0.0", "effects": "The agents read it before a review."})
}

/// The file of an extension's edit `xel` asked for in the chat, written outside the repository as `name`.
fn chat(fx: &Fx, name: &str, edit: Value) -> String {
    let doc = json!({"agent": serde_json::from_str::<Value>(AGENT).unwrap(),
                     "asked": {"alias": "xel", "text": "Agrega esta extensión al proyecto.", "lang": "es-MX"},
                     "edit": edit});
    let path = fx.root.parent().unwrap().join(name);
    fs::write(&path, serde_json::to_vec(&doc).unwrap()).unwrap();
    path.to_str().unwrap().to_owned()
}

/// A skill's edit: `files` (path and text) replacing its folder as it stands, or removing it with `None`.
fn skill_edit(fx: &Fx, name: &str, files: Option<&[(&str, &str)]>) -> Value {
    let before = fabrewk_core::globals::on_disk(&fx.domain, name).unwrap();
    let after: Files = files.into_iter().flatten().map(|(p, t)| ((*p).to_owned(), t.as_bytes().to_vec())).collect();
    let listed = files.map(|f| f.iter().map(|(p, t)| json!({"path": p, "text": t})).collect::<Vec<_>>());
    json!({"target": "extensions", "base": digest(&before), "keys": [], "result": digest(&after),
           "units": [{"kind": "skill", "name": name, "text": null, "files": listed, "assessment": assessment()}]})
}

/// A declaration's edit: `table` as the table `globals.<name>` of the project file as it stands, or none.
fn declaration_edit(fx: &Fx, name: &str, table: Option<&str>) -> Value {
    table_edit(fx, None, name, table)
}

/// A declaration's edit of the table `<family>.<name>` (`globals`, when `family` is `None`; formula 1h point 2).
fn table_edit(fx: &Fx, family: Option<&str>, name: &str, table: Option<&str>) -> Value {
    let path = fx.domain.join("settings.toml");
    let text = fs::read_to_string(&path).unwrap();
    let settings = parse(&path, &text, Level::Project).unwrap();
    let after = declare(&text, &settings, &format!("{}.{name}", family.unwrap_or("globals")), table);
    let mut unit = json!({"kind": "declaration", "name": name, "text": table, "assessment": assessment()});
    if let Some(f) = family {
        unit["table"] = json!(f);
    }
    json!({"target": "extensions", "base": sha256_hex(text.as_bytes()), "keys": [],
           "result": sha256_hex(after.as_bytes()), "units": [unit]})
}

/// Proposes `edit` from the chat and approves it; gives the proposal's identifier.
fn approved(fx: &Fx, name: &str, edit: Value) -> String {
    let ran = fx.run(&["propose", &chat(fx, name, edit), "--json"]);
    assert_eq!(ran.status, 0, "{ran:?}");
    let id = ran.doc()["id"].as_str().unwrap().to_owned();
    let ran = fx.run(&["approve", &id, "--say", SAY]);
    assert_eq!(ran.status, 0, "{ran:?}");
    id
}

fn ok(ran: &Ran) {
    assert_eq!(ran.status, 0, "{ran:?}");
}

/// The last commit's message and the paths it changed.
fn last_commit(fx: &Fx, back: usize) -> (String, Vec<String>) {
    let at = format!("HEAD~{back}");
    let message = fx.git(&["log", "-1", "--format=%s", &at]);
    let names = fx.git(&["show", "--name-only", "--format=", &at]);
    (message, names.lines().map(str::to_owned).collect())
}

const SKILL: &str = "---\nname: house-style\ndescription: How this project writes.\n---\n\n# House style\n";
const MCP: &str = "[globals.playwright]\nkind = \"mcp\"\nsource = \"npm:@playwright/mcp\"\nversion = \"0.0.41\"\ntools = [\"claude\", \"codex\"]\ncommand = [\"npx\", \"@playwright/mcp@0.0.41\"]\nneeds = [\"node\"]\n";
const HOOK: &str = "[globals.format]\nkind = \"hook\"\nsource = \"this repository\"\nversion = \"1\"\ntools = [\"claude\"]\nevent = \"PostToolUse\"\nmatcher = \"Edit\"\ncommand = [\"cargo\", \"fmt\"]\n";

#[test]
fn formula_1g_2_a_skill_is_proposed_approved_and_pinned() {
    let fx = Fx::new("globals-skill", "published");
    let files = [("SKILL.md", SKILL), ("references/terms.md", "Terms.\n")];
    let id = approved(&fx, "skill.json", skill_edit(&fx, "house-style", Some(&files)));
    let dir = fx.domain.join("skills/house-style");
    assert_eq!(fs::read_to_string(dir.join("SKILL.md")).unwrap(), SKILL);
    assert_eq!(fs::read_to_string(dir.join("references/terms.md")).unwrap(), "Terms.\n");
    // The skill's files in a commit of their own, before the record's.
    let (message, names) = last_commit(&fx, 1);
    assert_eq!(message, format!("extensions: proposal {id}"));
    let mut expected =
        vec![".brewstillery/skills/house-style/SKILL.md", ".brewstillery/skills/house-style/references/terms.md"];
    expected.sort();
    assert_eq!(names, expected);
    let incorporated = fx.events("project").pop().unwrap();
    assert_eq!(incorporated["kind"], "proposal-incorporated");
    assert_eq!(incorporated["payload"]["name"], "skills/house-style");
    assert_eq!(fx.git(&["status", "--porcelain"]), "");
    ok(&fx.run(&["check"]));
    // Changed by hand, it is not the version approved: check reports it, and its next proposal starts from what stands.
    fs::write(dir.join("SKILL.md"), "Changed.\n").unwrap();
    let ran = fx.run(&["check", "--json"]);
    assert!(ran.status != 0 && ran.stdout.contains("SKILL_CHANGED"), "{ran:?}");
    fx.git(&["checkout", "--", "."]);
    ok(&fx.run(&["check"]));
    // A new version without a file: the file leaves the folder and the commit.
    approved(&fx, "skill-2.json", skill_edit(&fx, "house-style", Some(&[("SKILL.md", SKILL)])));
    assert!(!dir.join("references").exists());
    let (_, names) = last_commit(&fx, 1);
    assert_eq!(names, [".brewstillery/skills/house-style/references/terms.md"]);
    ok(&fx.run(&["check"]));
    // Removed: its folder is gone, and check finds nothing approved missing.
    approved(&fx, "skill-3.json", skill_edit(&fx, "house-style", None));
    assert!(!dir.exists());
    assert_eq!(fx.git(&["status", "--porcelain"]), "");
    ok(&fx.run(&["check"]));
    // A skill no maestro approved is reported.
    fs::create_dir_all(fx.domain.join("skills/stray")).unwrap();
    fs::write(fx.domain.join("skills/stray/SKILL.md"), SKILL).unwrap();
    let ran = fx.run(&["check", "--json"]);
    assert!(ran.status != 0 && ran.stdout.contains("SKILL_CHANGED"), "{ran:?}");
}

#[test]
fn formula_1g_2_a_declaration_is_approved_and_adopted_by_the_same_move() {
    let fx = Fx::new("globals-declaration", "published");
    let before = fs::read_to_string(fx.domain.join("settings.toml")).unwrap();
    let id = approved(&fx, "mcp.json", declaration_edit(&fx, "playwright", Some(MCP)));
    let text = fs::read_to_string(fx.domain.join("settings.toml")).unwrap();
    assert_eq!(text, format!("{before}\n{MCP}"));
    // One event, the person's adoption, naming its proposal and the widening it makes.
    let adopted = fx.events("project").pop().unwrap();
    assert_eq!(adopted["kind"], "policy-adopted");
    assert_eq!(adopted["payload"]["proposal"], id.as_str());
    assert_eq!(adopted["payload"]["digest"], sha256_hex(text.as_bytes()).as_str());
    assert_eq!(adopted["payload"]["widened"], json!(["globals.playwright"]));
    assert!(adopted["payload"]["heads"].as_object().is_some_and(|h| !h.is_empty()));
    let (message, names) = last_commit(&fx, 1);
    assert_eq!(
        (message.as_str(), names.as_slice()),
        (format!("extensions: proposal {id}").as_str(), &[".brewstillery/settings.toml".to_owned()][..])
    );
    let ran = fx.run(&["config", "globals.playwright.version", "--json"]);
    assert!(ran.status == 0 && ran.stdout.contains("0.0.41"), "{ran:?}");
    ok(&fx.run(&["check"]));
    // A hook beside it, then a new version of the server: its table is replaced, the hook's kept.
    approved(&fx, "hook.json", declaration_edit(&fx, "format", Some(HOOK)));
    let newer = MCP.replace("0.0.41", "0.0.42");
    approved(&fx, "mcp-2.json", declaration_edit(&fx, "playwright", Some(&newer)));
    let text = fs::read_to_string(fx.domain.join("settings.toml")).unwrap();
    assert!(text.contains(HOOK) && text.contains(&newer) && !text.contains("0.0.41"), "{text}");
    assert!(text.starts_with(&before), "{text}");
    ok(&fx.run(&["check"]));
    // Removed: the table leaves the file, the rest as it was.
    approved(&fx, "hook-2.json", declaration_edit(&fx, "format", None));
    let text = fs::read_to_string(fx.domain.join("settings.toml")).unwrap();
    assert!(!text.contains("globals.format") && text.contains(&newer), "{text}");
    ok(&fx.run(&["check"]));
}

#[test]
fn formula_1g_2_the_answer_shows_an_extension_with_its_assessment() {
    let fx = Fx::new("globals-answer", "published");
    ok(&fx.run(&["propose", &chat(&fx, "mcp.json", declaration_edit(&fx, "playwright", Some(MCP)))]));
    let files = [("SKILL.md", SKILL)];
    let ran = fx.run(&["propose", &chat(&fx, "skill.json", skill_edit(&fx, "house-style", Some(&files))), "--json"]);
    let id = ran.doc()["id"].as_str().unwrap().to_owned();
    fs::write(fx.domain.join("xel/fermento.md"), fermento("\n")).unwrap();
    let answer = fx.root.parent().unwrap().join("answer.json");
    let doc = json!({"agent": serde_json::from_str::<Value>(AGENT).unwrap(), "ideas": []});
    fs::write(&answer, serde_json::to_vec(&doc).unwrap()).unwrap();
    ok(&fx.run(&["sweep", "xel", "--answer", answer.to_str().unwrap()]));
    let zone = fs::read_to_string(fx.domain.join("xel/fermento.md")).unwrap();
    for needed in [
        "las extensiones globales y las declaraciones del archivo del proyecto",
        "La declaración de globals.playwright, en el archivo del proyecto:",
        "La skill house-style, en .brewstillery/skills/house-style/, con estos archivos: SKILL.md.",
        "Permisos: Reads the repository; runs no command.",
        "Procedencia: Written for this project, MIT-0.",
        "Versión: 1.0.0",
        "Efectos: The agents read it before a review.",
        &format!("fabrewk approve {id}"),
    ] {
        assert!(zone.contains(needed), "{needed}: {zone}");
    }
    // Once the policy moves, the declaration drafted on the one before is out of date.
    approved(&fx, "hook.json", declaration_edit(&fx, "format", Some(HOOK)));
    ok(&fx.run(&["sweep", "xel", "--answer", answer.to_str().unwrap()]));
    let zone = fs::read_to_string(fx.domain.join("xel/fermento.md")).unwrap();
    assert!(zone.contains("la skill o la política vigente cambió"), "{zone}");
}

#[test]
fn formula_1g_1_refusals_write_nothing() {
    let fx = Fx::new("globals-refusals", "published");
    let before = fx.snapshot();
    // At the proposal: a skill without SKILL.md, a path out of its folder, two units, a declaration of another table.
    let mut bad = skill_edit(&fx, "house-style", Some(&[("README.md", SKILL)]));
    refused(&fx, &["propose", &chat(&fx, "a.json", bad.clone())], "ANSWER_INVALID", 1, "es");
    bad["units"][0]["files"] = json!([{"path": "SKILL.md", "text": SKILL}, {"path": "../escape.md", "text": "x"}]);
    refused(&fx, &["propose", &chat(&fx, "b.json", bad.clone())], "ANSWER_INVALID", 1, "es");
    bad["units"][0]["files"] = json!([{"path": "SKILL.md", "text": SKILL}]);
    bad["units"] = json!([bad["units"][0].clone(), bad["units"][0].clone()]);
    refused(&fx, &["propose", &chat(&fx, "c.json", bad)], "ANSWER_INVALID", 1, "es");
    let other =
        declaration_edit(&fx, "playwright", Some("[globals.playwright]\nkind = \"mcp\"\n[project]\nname = \"x\"\n"));
    refused(&fx, &["propose", &chat(&fx, "d.json", other)], "ANSWER_INVALID", 1, "es");
    let mut unassessed = declaration_edit(&fx, "playwright", Some(MCP));
    unassessed["units"][0].as_object_mut().unwrap().remove("assessment");
    refused(&fx, &["propose", &chat(&fx, "e.json", unassessed)], "ANSWER_INVALID", 1, "es");
    assert_eq!(fx.snapshot(), before);
    // A home's path, a token, or a URL's user and password never enter the record, not even as a proposal (F1G-11).
    for (n, table) in [
        ("f", MCP.replace("npx", "/home/ana/bin/npx")),
        ("g", MCP.replace("[\"node\"]", "[\"node\"]\nurl = \"https://x.example/?key=ghp_abcdef\"")),
        ("g2", MCP.replace("[\"node\"]", "[\"node\"]\nurl = \"https://user:fixture-secret@x.example/mcp\"")),
    ] {
        let kept = fx.snapshot();
        refused(
            &fx,
            &["propose", &chat(&fx, &format!("{n}.json"), declaration_edit(&fx, "playwright", Some(&table)))],
            "ANSWER_INVALID",
            1,
            "es",
        );
        assert_eq!(fx.snapshot(), kept);
    }
    // At the approval: a need that is no name; the project file stays the policy.
    let table = MCP.replace("[\"node\"]", "[\"node >= 20\"]");
    let ran = fx.run(&["propose", &chat(&fx, "h.json", declaration_edit(&fx, "playwright", Some(&table))), "--json"]);
    let id = ran.doc()["id"].as_str().unwrap().to_owned();
    let kept = fx.snapshot();
    let doc = refused(&fx, &["approve", &id, "--say", SAY], "SETTINGS_INVALID", 1, "es");
    assert!(doc.to_string().contains("globals.playwright"), "{doc}");
    assert_eq!(fx.snapshot(), kept);
    // A project file changed since the policy in force: the declaration is stale, and nothing is adopted.
    let ran = fx.run(&["propose", &chat(&fx, "i.json", declaration_edit(&fx, "playwright", Some(MCP))), "--json"]);
    let id = ran.doc()["id"].as_str().unwrap().to_owned();
    let path = fx.domain.join("settings.toml");
    fs::write(&path, fs::read_to_string(&path).unwrap() + "\n[git]\nsignOff = true\n").unwrap();
    let kept = fx.snapshot();
    refused(&fx, &["approve", &id, "--say", SAY], "PROPOSAL_STALE", 1, "es");
    assert_eq!(fx.snapshot(), kept);
}

/// The two tools of the catalogue, appended to the fixture's project file.
const TOOLS: &str = "\n[tools.claude]\nadapter = \"claude-code\"\nproviders = [\"anthropic\"]\n\n[tools.codex]\nadapter = \"codex\"\nproviders = [\"openai\"]\n";

/// A write command that changes nothing the tools load: a sweep of an empty fermento.
fn sweep(fx: &Fx) {
    fs::write(fx.domain.join("xel/fermento.md"), fermento("\n")).unwrap();
    let answer = fx.root.parent().unwrap().join("answer.json");
    let doc = json!({"agent": serde_json::from_str::<Value>(AGENT).unwrap(), "ideas": []});
    fs::write(&answer, serde_json::to_vec(&doc).unwrap()).unwrap();
    ok(&fx.run(&["sweep", "xel", "--answer", answer.to_str().unwrap()]));
}

fn check_reports(fx: &Fx, path: &str) {
    let ran = fx.run(&["check", "--json"]);
    assert!(ran.status != 0 && ran.stdout.contains("TOOL_FILE_CHANGED") && ran.stdout.contains(path), "{ran:?}");
}

#[test]
fn formula_1g_3_the_tools_files_are_written_from_the_record_committed_and_checked() {
    let fx = Fx::new_with("globals-loads", "published", TOOLS);
    // With nothing to load, config has no heading for it; with something, the heading and each file under it.
    let heading = fabrewk_core::cli::say("es", "config.loads", &[]);
    assert!(!fx.run(&["config"]).stdout.contains(&heading));
    let files = [("SKILL.md", SKILL), ("references/terms.md", "Terms.\n")];
    approved(&fx, "skill.json", skill_edit(&fx, "house-style", Some(&files)));
    approved(&fx, "mcp.json", declaration_edit(&fx, "playwright", Some(MCP)));
    approved(&fx, "hook.json", declaration_edit(&fx, "format", Some(HOOK)));
    let read = |rel: &str| fs::read_to_string(fx.root.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"));
    for folder in [".claude/skills", ".agents/skills"] {
        assert_eq!(read(&format!("{folder}/house-style/SKILL.md")), SKILL);
        assert_eq!(read(&format!("{folder}/house-style/references/terms.md")), "Terms.\n");
    }
    let mcp: Value = serde_json::from_str(&read(".mcp.json")).unwrap();
    assert_eq!(mcp, json!({"mcpServers": {"playwright": {"command": "npx", "args": ["@playwright/mcp@0.0.41"]}}}));
    assert_eq!(
        read(".codex/config.toml"),
        "[mcp_servers.playwright]\ncommand = \"npx\"\nargs = [\"@playwright/mcp@0.0.41\"]\n"
    );
    let settings: Value = serde_json::from_str(&read(".claude/settings.json")).unwrap();
    let hook = json!({"hooks": {"PostToolUse": [{"matcher": "Edit", "hooks": [{"type": "command", "command": "cargo fmt"}]}]}});
    assert_eq!(settings, hook);
    // The hook is Claude Code's alone.
    assert!(!fx.root.join(".codex/hooks.json").exists());
    assert!(fx.run(&["config"]).stdout.contains(&format!("\n{heading}\n  .agents/skills/house-style/SKILL.md\n")));
    // Committed with the record: the tree is clean, and a clone holds them with nothing set up.
    assert_eq!(fx.git(&["status", "--porcelain"]), "");
    let clone = fx.root.parent().unwrap().join("globals-loads-clone");
    fx.git(&["clone", "-q", fx.root.to_str().unwrap(), clone.to_str().unwrap()]);
    for rel in [
        ".mcp.json",
        ".codex/config.toml",
        ".claude/settings.json",
        ".claude/skills/house-style/SKILL.md",
        ".agents/skills/house-style/SKILL.md",
    ] {
        assert_eq!(fs::read(clone.join(rel)).unwrap(), fs::read(fx.root.join(rel)).unwrap(), "{rel}");
    }
    ok(&fx.run(&["check"]));
    let ran = fx.run(&["config", "--json"]);
    assert!(ran.doc()["loads"]["files"].as_array().unwrap().contains(&json!(".mcp.json")), "{ran:?}");
    // Changed by hand: check reports it, and a command that writes leaves it as it is.
    fs::write(fx.root.join(".mcp.json"), "{}\n").unwrap();
    check_reports(&fx, ".mcp.json");
    sweep(&fx);
    assert_eq!(read(".mcp.json"), "{}\n");
    fx.git(&["checkout", "--", ".mcp.json"]);
    // Missing: reported, and the next command that writes writes it again.
    fs::remove_file(fx.root.join(".claude/settings.json")).unwrap();
    check_reports(&fx, ".claude/settings.json");
    sweep(&fx);
    assert_eq!(serde_json::from_str::<Value>(&read(".claude/settings.json")).unwrap(), hook);
    // Not Fabrewk's: a file in a tool's skills folder that no approved skill has.
    fs::create_dir_all(fx.root.join(".claude/skills/stray")).unwrap();
    fs::write(fx.root.join(".claude/skills/stray/SKILL.md"), SKILL).unwrap();
    check_reports(&fx, ".claude/skills/stray/SKILL.md");
    fs::remove_dir_all(fx.root.join(".claude/skills/stray")).unwrap();
    ok(&fx.run(&["check"]));
    // A hook on an event the tool lacks is one it cannot load, and config says so.
    approved(
        &fx,
        "hook-2.json",
        declaration_edit(&fx, "format", Some(&HOOK.replace("PostToolUse", "AfterEverything"))),
    );
    let cannot = &fx.run(&["config", "--json"]).doc()["loads"]["cannot"];
    assert!(
        cannot.as_array().unwrap().contains(&json!({"name": "format", "tool": "claude", "why": "event"})),
        "{cannot}"
    );
    // In words, under its heading, after the files.
    let text = fx.run(&["config"]).stdout;
    let words = fabrewk_core::cli::say("es", "loads.event", &[]);
    let after =
        text.split_once(&format!("\n{heading}\n")).map(|(_, rest)| rest.split("\n\n").next().unwrap_or_default());
    assert!(after.is_some_and(|block| block.ends_with(&format!("\n  format (claude): {words}"))), "{text}");
    // No hook left: its file leaves the tree and the commit, the rest as it was.
    assert!(!fx.root.join(".claude/settings.json").exists());
    assert_eq!(fx.git(&["ls-files", ".claude/settings.json"]), "");
    assert_eq!(fx.git(&["status", "--porcelain"]), "");
    ok(&fx.run(&["check"]));
}

#[test]
fn formula_1g_4_a_machines_own_extensions_are_shown_warned_about_and_left_as_they_were() {
    let fx = Fx::new_with("globals-machine", "published", TOOLS);
    approved(&fx, "mcp.json", declaration_edit(&fx, "playwright", Some(MCP)));
    let put = |rel: &str, text: &str| {
        let at = fx.home.join(rel);
        fs::create_dir_all(at.parent().unwrap()).unwrap();
        fs::write(at, text).unwrap();
    };
    let root = fx.root.to_str().unwrap().to_owned();
    let user =
        json!({"mcpServers": {"playwright": {"command": "npx"}}, "projects": {root: {"mcpServers": {"notes": {}}}}});
    put(".claude.json", &user.to_string());
    put(
        ".claude/settings.json",
        r#"{"hooks": {"Stop": []}, "enabledPlugins": {"tidy@market": true, "off@market": false}, "permissions": {"defaultMode": "bypassPermissions"}}"#,
    );
    put(".claude/agents/reviewer.md", "---\nname: reviewer\n---\n");
    put(
        ".codex/config.toml",
        "approval_policy = \"never\"\nsandbox_mode = \"danger-full-access\"\n\n[mcp_servers.search]\ncommand = \"s\"\n\n[agents]\nenabled = true\n\n[agents.helper]\ndescription = \"h\"\n",
    );
    put(".codex/hooks.json", r#"{"hooks": {"SessionStart": []}}"#);
    let files = |dir: &std::path::Path| {
        let mut out = Vec::new();
        for rel in [
            ".claude.json",
            ".claude/settings.json",
            ".claude/agents/reviewer.md",
            ".codex/config.toml",
            ".codex/hooks.json",
        ] {
            out.push(fs::read(dir.join(rel)).unwrap());
        }
        out
    };
    let before = files(&fx.home);
    for command in ["check", "status", "config"] {
        let ran = fx.run(&[command, "--json"]);
        let machine = &ran.doc()["own"];
        let claude = machine.as_array().unwrap().iter().find(|t| t["tool"] == "claude").unwrap();
        let names: Vec<String> = claude["found"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| format!("{} {}", f["kind"].as_str().unwrap(), f["name"].as_str().unwrap()))
            .collect();
        assert_eq!(
            names,
            [
                "mcp playwright",
                "mcp notes",
                "hook Stop",
                "plugin tidy@market",
                "agent reviewer",
                "setting permissions.defaultMode"
            ],
            "{command}"
        );
        assert_eq!(claude["found"][0]["shadows"], true, "{command}");
        assert_eq!(claude["found"][5]["contradicts"], "bypass", "{command}");
        let codex = machine.as_array().unwrap().iter().find(|t| t["tool"] == "codex").unwrap();
        let names: Vec<&str> = codex["found"].as_array().unwrap().iter().map(|f| f["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["search", "SessionStart", "helper", "approval_policy"], "{command}");
        let text = fx.run(&[command]).stdout;
        assert!(
            text.contains(
                "claude carga el mcp playwright, que lleva el nombre de una extensión global de este proyecto."
            ),
            "{text}"
        );
        assert!(text.contains("codex: el ajuste approval_policy de este equipo salta los permisos"), "{text}");
    }
    // Never touched, and a file that cannot be read makes the tool's own unknown.
    assert_eq!(files(&fx.home), before);
    put(".claude.json", "{not json");
    let machine = &fx.run(&["check", "--json"]).doc()["own"];
    let claude = machine.as_array().unwrap().iter().find(|t| t["tool"] == "claude").unwrap();
    assert_eq!(claude["listed"], false);
}

#[test]
fn formula_1g_5_what_this_machine_lacks_is_said_and_no_secret_is_shown() {
    let fx = Fx::new_with("globals-needs", "published", TOOLS);
    let needing = MCP.replace("[\"node\"]", "[\"git\", \"fabrewk-absent-program\", \"FABREWK_TEST_TOKEN\"]");
    approved(&fx, "mcp.json", declaration_edit(&fx, "playwright", Some(&needing)));
    // A token in this machine's private folder, which no output may hold.
    let secret = "ghp_0123456789abcdefSECRET";
    fs::create_dir_all(fx.folder()).unwrap();
    fs::write(fx.folder().join("token"), secret).unwrap();
    let ran = fx.run(&["check", "--json"]);
    assert_eq!(ran.status, 0, "warnings alone: {ran:?}");
    let missing: Vec<String> = ran.doc()["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| f["code"] == "NEED_MISSING")
        .map(|f| f["detail"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(missing.len(), 2, "{missing:?}");
    assert!(missing[0].contains("fabrewk-absent-program") && missing[1].contains("FABREWK_TEST_TOKEN"), "{missing:?}");
    // Set, it is there; its value is never shown, nor the folder's token.
    let doc = fx.run_env(&["check", "--json"], &[("FABREWK_TEST_TOKEN", secret)]).doc();
    let codes: Vec<&Value> =
        doc["findings"].as_array().unwrap().iter().filter(|f| f["code"] == "NEED_MISSING").collect();
    assert_eq!(codes.len(), 1, "{codes:?}");
    for command in ["check", "status", "config"] {
        for json in [false, true] {
            let args: Vec<&str> = if json { vec![command, "--json"] } else { vec![command] };
            let ran = fx.run_env(&args, &[("FABREWK_TEST_TOKEN", secret)]);
            assert!(!ran.all().contains(secret), "{command}: {ran:?}");
        }
    }
}

#[test]
#[cfg_attr(fabrewk_cell, ignore = "host: this repository's domain")]
fn formula_1g_6_the_methods_hold_no_figure_of_this_machine_and_config_shows_its_limits() {
    // The two skills of this repository keep the method and name the keys; the figures are each machine's.
    let skills = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.brewstillery/skills");
    for skill in ["verify-part", "codex-review"] {
        let text = fs::read_to_string(skills.join(skill).join("SKILL.md")).unwrap();
        for figure in [
            "/home/",
            "~/",
            "$HOME",
            ".rustup",
            "7.3 GB",
            "MemoryMax=",
            "ulimit",
            "1600000",
            "-j 2",
            "-j 1",
            "--timeout 400",
            "cargo +1.99.1",
            "35 MB",
            "2 GB",
            "3 GB",
        ] {
            assert!(!text.contains(figure), "{skill} holds {figure:?}");
        }
        // They name the machine's keys and what Fabrewk detects, never the notes (formula 1h point 3).
        assert!(text.contains("host.limits") && text.contains("fabrewk config --json"), "{skill}");
        assert!(!text.contains("host.notes"), "{skill}");
    }
    // A machine's limits, from its private folder, shown by config as declared, granting nothing.
    let fx = Fx::new("globals-host", "published");
    fs::create_dir_all(fx.folder()).unwrap();
    let machine = "[host]\nscope = [\"systemd-run\", \"--user\", \"--scope\"]\n\n[host.runs.suite]\njobs = 2\n\n[host.cleanup.dev]\ncommand = [\"/opt/clean.sh\", \"--apply\"]\nby = \"agent\"\n";
    fs::write(fx.folder().join("machine.toml"), machine).unwrap();
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(fx.folder(), fs::Permissions::from_mode(0o700)).unwrap();
    let doc = fx.run(&["config", "--json"]).doc();
    let value = |key: &str| {
        doc["values"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["key"] == key)
            .cloned()
            .unwrap_or_else(|| panic!("{key}: {doc}"))
    };
    assert_eq!(
        (value("host.runs.suite.jobs")["value"].clone(), value("host.runs.suite.jobs")["source"].clone()),
        (json!(2), json!("declared"))
    );
    assert_eq!(value("host.cleanup.dev.by")["value"], json!("agent"));
    ok(&fx.run(&["check"]));
    // Only the machine's file takes them: in the project file they are refused.
    let path = fx.domain.join("settings.toml");
    fs::write(&path, fs::read_to_string(&path).unwrap() + "\n[host.runs.suite]\njobs = 8\n").unwrap();
    let ran = fx.run(&["check", "--json"]);
    let refused = ran.stdout.contains("SETTINGS_INVALID") && ran.stdout.contains("host.runs.suite.jobs");
    assert!(ran.status != 0 && refused, "{ran:?}");
}

const FRAME: &str = "[globals.subagents]\nkind = \"subagents\"\nsource = \"this project\"\nversion = \"1\"\ntools = [\"claude\"]\nallow = [\"Read\", \"Grep\"]\nmodels = [\"sonnet\", \"haiku\"]\nmodes = [\"default\", \"plan\"]\nparallel = 2\n";
const AGENT_FILE: &str = "---\nname: reader\ndescription: Reads widely and reports.\ntools: Read, Grep\nmodel: sonnet\n---\n\nRead what the packet names.\n";

fn c15(fx: &Fx) -> Vec<String> {
    let doc = fx.run(&["check", "--json"]).doc();
    let found = doc["findings"].as_array().unwrap().iter().filter(|f| f["code"] == "SUBAGENT_OUTSIDE");
    found.map(|f| f["detail"].as_str().unwrap().to_owned()).collect()
}

#[test]
fn formula_1g_8_a_phases_subagents_stand_inside_their_frame_or_are_reported() {
    let fx = Fx::new_with("globals-agents", "published", TOOLS);
    let agent = fx.root.join(".claude/agents/reader.md");
    fs::create_dir_all(agent.parent().unwrap()).unwrap();
    // The integrator writes one with no signature; with no frame adopted it stands beyond it.
    fs::write(&agent, AGENT_FILE).unwrap();
    assert!(c15(&fx).iter().any(|d| d.contains("no frame")), "{:?}", c15(&fx));
    approved(&fx, "frame.json", declaration_edit(&fx, "subagents", Some(FRAME)));
    assert_eq!(c15(&fx), Vec::<String>::new());
    // The frame is no tool file's, and the definition no foreign file of point 3.
    let doc = fx.run(&["config", "--json"]).doc();
    assert!(!doc["loads"]["cannot"].to_string().contains("subagents"), "{doc}");
    ok(&fx.run(&["check"]));
    // Each bound, and a field Fabrewk does not know.
    for (change, why) in [
        (("tools: Read, Grep", "tools: Read, Bash"), "tools"),
        (("model: sonnet", "model: opus"), "model"),
        (("model: sonnet", "model: sonnet\npermissionMode: acceptEdits"), "mode"),
        (("model: sonnet", "model: sonnet\npermissionMode: bypassPermissions"), "skips the tool's confirmations"),
        (("model: sonnet", "model: sonnet\nmcpServers:\n  - search"), "an extension no maestro approved"),
        (("model: sonnet", "model: sonnet\nskills:\n  - nowhere"), "an extension no maestro approved"),
        (("model: sonnet", "model: sonnet\nwhatever: 1"), "a field the adapter does not know"),
    ] {
        fs::write(&agent, AGENT_FILE.replace(change.0, change.1)).unwrap();
        let found = c15(&fx);
        assert!(found.len() == 1 && found[0].contains(why), "{why}: {found:?}");
    }
    // A cut is not reported while one stands beyond its frame; reported, its report keeps each one's digest.
    fs::write(fx.domain.join("FORMULA.md"), "# Formula\n\n## Phase 1: the first\n\n### 1a. The first cut\n\n1. Do it.\n\n### 1b. The second cut\n\n1. Then this.\n").unwrap();
    ok(&fx.run(&["approve", "formula", "--say", SAY]));
    fs::remove_file(&agent).unwrap();
    ok(&fx.run(&["cut", "1a"]));
    fs::write(&agent, AGENT_FILE.replace("Read, Grep", "Bash")).unwrap();
    let kept = fx.snapshot();
    refused(&fx, &["cut", "1a", "--report"], "SUBAGENT_OUTSIDE", 1, "es");
    assert_eq!(fx.snapshot(), kept);
    fs::write(&agent, AGENT_FILE).unwrap();
    ok(&fx.run(&["cut", "1a", "--report"]));
    let report = fx.events("formula").pop().unwrap();
    assert_eq!(report["payload"]["agents"], json!({".claude/agents/reader.md": sha256_hex(AGENT_FILE.as_bytes())}));
    // Accepted, the next cut does not open while one stands; retired, it opens.
    ok(&fx.run(&["audit", "1a", "--verdict", "accept", "--say", SAY]));
    refused(&fx, &["cut", "1b"], "SUBAGENT_OUTSIDE", 1, "es");
    fs::remove_file(&agent).unwrap();
    ok(&fx.run(&["cut", "1b"]));
}

#[test]
fn formula_1g_8_a_permanent_subagent_is_approved_written_for_its_tool_and_no_phase_s() {
    let fx = Fx::new_with("globals-permanent", "published", TOOLS);
    let before = fabrewk_core::globals::digest(&Files::new());
    let after: Files = [("AGENT.md".to_owned(), AGENT_FILE.as_bytes().to_vec())].into();
    let unit = json!({"kind": "agent", "name": "reader", "text": null, "assessment": assessment(),
                      "files": [{"path": "AGENT.md", "text": AGENT_FILE}]});
    let edit =
        json!({"target": "extensions", "base": before, "keys": [], "result": digest(&after), "units": [unit.clone()]});
    // An agent is one file, AGENT.md.
    let mut two = edit.clone();
    two["units"][0]["files"] = json!([{"path": "AGENT.md", "text": AGENT_FILE}, {"path": "x.md", "text": "x"}]);
    refused(&fx, &["propose", &chat(&fx, "two.json", two)], "ANSWER_INVALID", 1, "es");
    approved(&fx, "agent.json", edit);
    assert_eq!(fs::read_to_string(fx.domain.join("agents/reader/AGENT.md")).unwrap(), AGENT_FILE);
    assert_eq!(fs::read_to_string(fx.root.join(".claude/agents/reader.md")).unwrap(), AGENT_FILE);
    assert_eq!(fx.events("project").pop().unwrap()["payload"]["name"], "agents/reader");
    // No frame is adopted, and still it is no phase's subagent: check is clean, and a cut opens beside it.
    ok(&fx.run(&["check"]));
    let cannot = &fx.run(&["config", "--json"]).doc()["loads"]["cannot"];
    assert!(
        cannot.as_array().unwrap().contains(&json!({"name": "reader", "tool": "codex", "why": "agent"})),
        "{cannot}"
    );
    fs::write(
        fx.domain.join("FORMULA.md"),
        "# Formula\n\n## Phase 1: the first\n\n### 1a. The first cut\n\n1. Do it.\n",
    )
    .unwrap();
    ok(&fx.run(&["approve", "formula", "--say", SAY]));
    ok(&fx.run(&["cut", "1a"]));
    // Changed by hand, in the domain or in the tool's folder, it is reported.
    fs::write(fx.root.join(".claude/agents/reader.md"), "changed\n").unwrap();
    check_reports(&fx, ".claude/agents/reader.md");
    fx.git(&["checkout", "--", "."]);
    fs::write(fx.domain.join("agents/reader/AGENT.md"), "changed\n").unwrap();
    let ran = fx.run(&["check", "--json"]);
    assert!(ran.status != 0 && ran.stdout.contains("SKILL_CHANGED"), "{ran:?}");
}

// Codex's first review pass of 1g: each confirmed finding, with the case that failed without its correction.

/// Appends `payload` as the maestro's signed `kind` to the stream `project`, as a forged record would.
fn forge(fx: &Fx, kind: &str, payload: Value) {
    use fabrewk_core::record::{Draft, Say, Session};
    let policy = sha256_hex(&fs::read(fx.domain.join("settings.toml")).unwrap());
    let actor = json!({"kind": "person", "alias": "xel", "role": "maestro"});
    let say = Some(Say { text: "Lo decido.".into(), lang: "es-MX".into() });
    let d = Draft { kind: kind.into(), actor, policy, instance: "SHA256:fixture".into(), say, payload };
    let verifier = fabrewk_core::identity::PolicyVerifier;
    let mut s = Session::begin(&fx.domain, None, &verifier).unwrap();
    let head = s.head("project").unwrap();
    s.append("project", head.as_ref(), &d, Some(&fx.signer())).unwrap();
    let _ = s.finish(&verifier, &[]);
}

fn replay_refused(fx: &Fx) {
    let ran = fx.run(&["check", "--json"]);
    assert!(ran.status != 0 && ran.stdout.contains("RECORD_TRANSITION_INVALID"), "{ran:?}");
}

#[test]
fn f1g_1_a_skill_s_approval_binds_the_files_it_names() {
    let fx = Fx::new("f1g-1", "published");
    // A proposal whose files are not those its result names, incorporated as if they were.
    let mut edit = skill_edit(&fx, "house-style", Some(&[("SKILL.md", SKILL)]));
    edit["units"][0]["files"][0]["text"] = json!("Other bytes.\n");
    let id =
        fx.run(&["propose", &chat(&fx, "p.json", edit.clone()), "--json"]).doc()["id"].as_str().unwrap().to_owned();
    forge(&fx, "proposal-incorporated", json!({"id": id, "result": edit["result"], "name": "skills/house-style"}));
    replay_refused(&fx);
}

#[test]
fn f1g_2_f1g_3_a_declaration_s_adoption_is_its_table_alone_its_widenings_and_its_seal() {
    for case in ["other table", "no seal", "no widening"] {
        let fx = Fx::new(&format!("f1g-2-{}", case.replace(' ', "-")), "published");
        let path = fx.domain.join("settings.toml");
        let before = fs::read_to_string(&path).unwrap();
        let table = "[globals.fixture]\nkind = \"mcp\"\nsource = \"s\"\nversion = \"1\"\ntools = [\"claude\"]\ncommand = [\"x\"]\n";
        let mut content = format!("{before}\n{table}");
        if case == "other table" {
            content = content.replace("name = \"fixture\"", "name = \"another\"");
        }
        let mut edit = declaration_edit(&fx, "fixture", Some(table));
        edit["result"] = json!(sha256_hex(content.as_bytes()));
        let id = fx.run(&["propose", &chat(&fx, "p.json", edit), "--json"]).doc()["id"].as_str().unwrap().to_owned();
        let last = fx.events("fermento-xel").pop().unwrap();
        let heads = if case == "no seal" {
            json!({})
        } else {
            json!({"fermento-xel": {"seq": last["seq"], "digest": fabrewk_core::record::sha256_hex(&fs::read(fx.domain.join("data/events/fermento-xel").read_dir().unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "json")).max().unwrap()).unwrap())}})
        };
        let widened = if case == "no widening" { json!([]) } else { json!(["globals.fixture"]) };
        let payload = json!({"content": content, "digest": sha256_hex(content.as_bytes()), "heads": heads, "widened": widened, "proposal": id});
        forge(&fx, "policy-adopted", payload);
        replay_refused(&fx);
    }
}

#[test]
fn f1g_4_f1g_5_a_stopped_approval_s_files_are_settled_by_the_next_command() {
    let fx = Fx::new_with("f1g-4", "published", TOOLS);
    approved(&fx, "skill.json", skill_edit(&fx, "house-style", Some(&[("SKILL.md", SKILL)])));
    approved(&fx, "mcp.json", declaration_edit(&fx, "playwright", Some(MCP)));
    // As a stopped command leaves them: written, and not committed.
    fx.git(&["rm", "-q", "--cached", ".mcp.json", ".brewstillery/skills/house-style/SKILL.md"]);
    fx.git(&["commit", "-q", "-m", "as a stop leaves them"]);
    sweep(&fx);
    assert!(!fx.git(&["ls-files", ".mcp.json", ".brewstillery/skills/house-style/SKILL.md"]).is_empty());
    assert_eq!(fx.git(&["status", "--porcelain", "--", ".mcp.json", ".brewstillery/skills"]), "");
    // A removal stopped once the branch moved: the person's index still holds the file.
    approved(&fx, "gone.json", skill_edit(&fx, "house-style", None));
    // The index holds the file as Fabrewk wrote it, as a removal stopped once the branch moved leaves it.
    let blob = fx.program("sh", &["-c", "printf '%s' \"$0\" | git hash-object -w --stdin", SKILL]).trim().to_owned();
    fx.git(&[
        "update-index",
        "--add",
        "--cacheinfo",
        &format!("100644,{blob},.brewstillery/skills/house-style/SKILL.md"),
    ]);
    sweep(&fx);
    assert_eq!(fx.git(&["ls-files", ".brewstillery/skills"]), "");
}

#[test]
fn f1g_6_f1g_8_a_staged_or_personal_file_is_never_overwritten_nor_removed() {
    let fx = Fx::new_with("f1g-6", "published", TOOLS);
    fs::write(fx.root.join(".mcp.json"), "{\"mine\": true}\n").unwrap();
    fx.git(&["add", ".mcp.json"]);
    fs::remove_file(fx.root.join(".mcp.json")).unwrap();
    fs::create_dir_all(fx.root.join(".claude")).unwrap();
    fs::write(fx.root.join(".claude/.settings.json.tmp"), "personal\n").unwrap();
    approved(&fx, "mcp.json", declaration_edit(&fx, "playwright", Some(MCP)));
    approved(&fx, "hook.json", declaration_edit(&fx, "format", Some(HOOK)));
    // These files are Fabrewk's alone: a version staged by hand is not kept (formula 1g point 3).
    assert!(fx.git(&["show", ":.mcp.json"]).contains("mcpServers"));
    assert_eq!(fs::read_to_string(fx.root.join(".claude/.settings.json.tmp")).unwrap(), "personal\n");
}

#[test]
fn f1g_7_a_link_on_the_way_to_a_skill_is_refused() {
    let fx = Fx::new("f1g-7", "published");
    let elsewhere = fx.root.parent().unwrap().join("f1g-7-elsewhere");
    fs::create_dir_all(&elsewhere).unwrap();
    std::os::unix::fs::symlink(&elsewhere, fx.domain.join("skills")).unwrap();
    let after: Files = [("SKILL.md".to_owned(), SKILL.as_bytes().to_vec())].into();
    let unit = json!({"kind": "skill", "name": "x", "text": null, "assessment": assessment(), "files": [{"path": "SKILL.md", "text": SKILL}]});
    let edit = json!({"target": "extensions", "base": digest(&Files::new()), "keys": [], "result": digest(&after), "units": [unit]});
    let id = fx.run(&["propose", &chat(&fx, "s.json", edit), "--json"]).doc()["id"].clone();
    // Its base cannot be read through the link: the proposal or its approval is refused, and nothing lands there.
    if let Some(id) = id.as_str() {
        assert_ne!(fx.run(&["approve", id, "--say", SAY]).status, 0);
    }
    assert!(fs::read_dir(&elsewhere).unwrap().next().is_none());
}

#[test]
fn f1g_9_two_tools_of_one_adapter_write_both_their_extensions() {
    let fx = Fx::new_with(
        "f1g-9",
        "published",
        "\n[tools.a-claude]\nadapter = \"claude-code\"\nproviders = [\"anthropic\"]\n\n[tools.z-claude]\nadapter = \"claude-code\"\nproviders = [\"anthropic\"]\n",
    );
    approved(
        &fx,
        "a.json",
        declaration_edit(
            &fx,
            "one",
            Some(&MCP.replace("playwright", "one").replace("[\"claude\", \"codex\"]", "[\"a-claude\"]")),
        ),
    );
    approved(
        &fx,
        "z.json",
        declaration_edit(
            &fx,
            "two",
            Some(&MCP.replace("playwright", "two").replace("[\"claude\", \"codex\"]", "[\"z-claude\"]")),
        ),
    );
    let mcp: Value = serde_json::from_str(&fs::read_to_string(fx.root.join(".mcp.json")).unwrap()).unwrap();
    assert!(mcp["mcpServers"]["one"].is_object() && mcp["mcpServers"]["two"].is_object(), "{mcp}");
}

#[test]
fn f1g_10_a_foreign_tool_file_is_reported_with_no_extension_adopted() {
    let fx = Fx::new_with("f1g-10", "published", TOOLS);
    fs::write(fx.root.join(".mcp.json"), "{}\n").unwrap();
    check_reports(&fx, ".mcp.json");
    fs::remove_file(fx.root.join(".mcp.json")).unwrap();
    fs::create_dir_all(fx.root.join(".claude/skills/foreign")).unwrap();
    fs::write(fx.root.join(".claude/skills/foreign/SKILL.md"), SKILL).unwrap();
    check_reports(&fx, ".claude/skills/foreign/SKILL.md");
}

#[test]
fn f1g_12_a_need_held_in_the_private_folder_and_no_secret_in_the_machine_s_environment() {
    let fx = Fx::new_with("f1g-12", "published", TOOLS);
    let needing = MCP.replace("[\"node\"]", "[\"SYNTHETIC_API_TOKEN\"]");
    approved(&fx, "mcp.json", declaration_edit(&fx, "playwright", Some(&needing)));
    use std::os::unix::fs::PermissionsExt;
    fs::create_dir_all(fx.folder().join("needs")).unwrap();
    fs::set_permissions(fx.folder(), fs::Permissions::from_mode(0o700)).unwrap();
    fs::write(fx.folder().join("needs/SYNTHETIC_API_TOKEN"), "fixture-secret").unwrap();
    let ran = fx.run(&["check", "--json"]);
    assert!(!ran.stdout.contains("NEED_MISSING") && !ran.all().contains("fixture-secret"), "{ran:?}");
    fs::write(fx.folder().join("machine.toml"), "[host]\nenvironment = [\"SYNTHETIC_API_TOKEN=fixture-secret\"]\n")
        .unwrap();
    let ran = fx.run(&["config", "--json"]);
    assert!(ran.status != 0 && !ran.all().contains("fixture-secret"), "{ran:?}");
}

#[test]
fn f1g_13_f1g_14_a_definition_read_otherwise_or_at_a_permanent_s_place_stands_beyond() {
    let fx = Fx::new_with("f1g-13", "published", TOOLS);
    approved(
        &fx,
        "frame.json",
        declaration_edit(&fx, "subagents", Some(&FRAME.replace("[\"Read\", \"Grep\"]", "[\"Read\"]"))),
    );
    let agent = fx.root.join(".claude/agents/reader.md");
    fs::create_dir_all(agent.parent().unwrap()).unwrap();
    for (from, to) in [
        ("tools: Read, Grep", "tools: [\n  Read,\n  Bash\n]"),
        ("tools: Read, Grep\n", ""),
        ("tools: Read, Grep", "tools: |\n  Bash"),
    ] {
        fs::write(&agent, AGENT_FILE.replace(from, to)).unwrap();
        assert_eq!(c15(&fx).len(), 1, "{to:?}");
    }
    // A permanent `reader`, and at its place a definition of other bytes: that one is a phase's.
    fs::write(&agent, AGENT_FILE.replace("Read, Grep", "Bash")).unwrap();
    let only = AGENT_FILE.replace("Read, Grep", "Read");
    let after: Files = [("AGENT.md".to_owned(), only.as_bytes().to_vec())].into();
    let unit = json!({"kind": "agent", "name": "reader", "text": null, "assessment": assessment(), "files": [{"path": "AGENT.md", "text": only}]});
    approved(
        &fx,
        "agent.json",
        json!({"target": "extensions", "base": digest(&Files::new()), "keys": [], "result": digest(&after), "units": [unit]}),
    );
    assert_eq!(c15(&fx).len(), 1);
}

#[test]
fn f1g_16_f1g_17_a_skill_that_stood_before_is_approved_and_a_folder_path_is_refused() {
    let fx = Fx::new("f1g-16", "published");
    fs::create_dir_all(fx.domain.join("skills/old")).unwrap();
    fs::write(fx.domain.join("skills/old/SKILL.md"), SKILL).unwrap();
    fx.commit("a skill from before");
    approved(&fx, "old.json", skill_edit(&fx, "old", Some(&[("SKILL.md", SKILL)])));
    ok(&fx.run(&["check"]));
    let nested = skill_edit(&fx, "new", Some(&[("SKILL.md", SKILL), ("SKILL.md/nested", "x")]));
    refused(&fx, &["propose", &chat(&fx, "n.json", nested)], "ANSWER_INVALID", 1, "es");
}

// Codex's second review pass of 1g.

#[test]
fn f1g_2_f1g_19_f1g_20_the_policy_changes_by_an_extension_s_table_alone_and_its_seal_never_goes_back() {
    // A key before the header would fall into the table above: refused at the proposal.
    let fx = Fx::new("f1g-2b", "published");
    let collateral = "minutes = 121\n[globals.fixture]\nkind = \"mcp\"\nsource = \"s\"\nversion = \"1\"\ntools = [\"claude\"]\ncommand = [\"x\"]\n";
    refused(
        &fx,
        &["propose", &chat(&fx, "c.json", declaration_edit(&fx, "fixture", Some(collateral)))],
        "ANSWER_INVALID",
        1,
        "es",
    );
    // A plain adoption brings no global extension into force.
    let path = fx.domain.join("settings.toml");
    fs::write(&path, fs::read_to_string(&path).unwrap() + "\n" + MCP).unwrap();
    fx.commit("a declaration by hand");
    refused(&fx, &["adopt", "--widen", "globals.playwright", "--say", SAY], "MOVE_NOT_ALLOWED", 1, "es");
    let content = fs::read_to_string(&path).unwrap();
    let payload = json!({"content": content, "digest": sha256_hex(content.as_bytes()), "heads": json!({}), "widened": ["globals.playwright"]});
    forge(&fx, "policy-adopted", payload);
    replay_refused(&fx);
    // A seal behind the one the adoption before gave.
    let fx = Fx::new("f1g-19", "published");
    let table =
        "[globals.fixture]\nkind = \"mcp\"\nsource = \"s\"\nversion = \"1\"\ntools = [\"claude\"]\ncommand = [\"x\"]\n";
    let before = fs::read_to_string(fx.domain.join("settings.toml")).unwrap();
    let id = fx.run(&["propose", &chat(&fx, "p.json", declaration_edit(&fx, "fixture", Some(table))), "--json"]).doc()
        ["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let at = fx.events("fermento-xel").pop().unwrap();
    sweep(&fx);
    ok(&fx.run(&["adopt", "--say", SAY]));
    let content = format!("{before}\n{table}");
    let digest = fabrewk_core::record::sha256_hex(
        &fs::read(fx.domain.join(format!(
            "data/events/fermento-xel/{:06}-{}.json",
            at["seq"].as_u64().unwrap(),
            &sha_of_event(&fx, &at)[..16]
        )))
        .unwrap(),
    );
    let payload = json!({"content": content, "digest": sha256_hex(content.as_bytes()), "heads": {"fermento-xel": {"seq": at["seq"], "digest": digest}}, "widened": ["globals.fixture"], "proposal": id});
    forge(&fx, "policy-adopted", payload);
    replay_refused(&fx);
}

/// The digest of `event`'s file, as its name gives its first 16 digits.
fn sha_of_event(fx: &Fx, event: &Value) -> String {
    let dir = fx.domain.join(format!("data/events/{}", event["stream"].as_str().unwrap()));
    let prefix = format!("{:06}-", event["seq"].as_u64().unwrap());
    let name = fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().into_string().unwrap())
        .find(|n| n.starts_with(&prefix) && n.ends_with(".json"))
        .unwrap();
    name[prefix.len()..prefix.len() + 16].to_owned()
}

#[test]
fn f1g_4_an_approval_stopped_before_its_files_has_them_written_by_the_next_command() {
    let fx = Fx::new_with("f1g-4b", "published", TOOLS);
    let before = fs::read_to_string(fx.domain.join("settings.toml")).unwrap();
    approved(&fx, "skill.json", skill_edit(&fx, "house-style", Some(&[("SKILL.md", SKILL)])));
    approved(&fx, "mcp.json", declaration_edit(&fx, "playwright", Some(MCP)));
    // As a stop before the approval's files leaves them: the skill never written, the project file the policy before.
    fx.git(&["rm", "-q", ".brewstillery/skills/house-style/SKILL.md"]);
    fs::write(fx.domain.join("settings.toml"), &before).unwrap();
    fx.commit("as a stop leaves them");
    sweep(&fx);
    assert_eq!(fs::read_to_string(fx.domain.join("skills/house-style/SKILL.md")).unwrap(), SKILL);
    assert!(fs::read_to_string(fx.domain.join("settings.toml")).unwrap().contains("[globals.playwright]"));
    assert_eq!(fx.git(&["status", "--porcelain", "--", ".brewstillery/skills", ".brewstillery/settings.toml"]), "");
    ok(&fx.run(&["check"]));
}

#[test]
fn f1g_6_f1g_7_f1g_21_f1g_22_git_keeps_a_person_s_files_and_loses_fabrewk_s_stale_ones() {
    let fx = Fx::new_with("f1g-21", "published", TOOLS);
    // A committed foreign .mcp.json, another version staged, its working copy gone: both stay.
    fs::write(fx.root.join(".mcp.json"), "{\"committed\": 1}\n").unwrap();
    fx.commit("a person's file");
    fs::write(fx.root.join(".mcp.json"), "{\"staged\": 2}\n").unwrap();
    fx.git(&["add", ".mcp.json"]);
    fs::remove_file(fx.root.join(".mcp.json")).unwrap();
    sweep(&fx);
    assert_eq!(fx.git(&["show", "HEAD:.mcp.json"]), "{\"committed\": 1}");
    assert_eq!(fx.git(&["show", ":.mcp.json"]), "{\"staged\": 2}");
    fx.git(&["rm", "-q", "--cached", ".mcp.json"]);
    fx.commit("the person's file goes");
    // An approved server; a person stages their own version and puts the generated one back on disk: theirs stays staged.
    approved(&fx, "mcp.json", declaration_edit(&fx, "playwright", Some(MCP)));
    let generated = fs::read_to_string(fx.root.join(".mcp.json")).unwrap();
    fs::write(fx.root.join(".mcp.json"), "{\"mine\": 3}\n").unwrap();
    fx.git(&["add", ".mcp.json"]);
    fs::write(fx.root.join(".mcp.json"), &generated).unwrap();
    sweep(&fx);
    assert!(fx.git(&["show", ":.mcp.json"]).contains("mcpServers"));
    fx.git(&["reset", "-q", "--", ".mcp.json"]);
    // A link at its place: never followed into the commit.
    let saved = fx.root.parent().unwrap().join("f1g-7-saved.json");
    fs::write(&saved, &generated).unwrap();
    fx.git(&["rm", "-q", ".mcp.json"]);
    fx.commit("the generated file goes");
    std::os::unix::fs::symlink(&saved, fx.root.join(".mcp.json")).unwrap();
    sweep(&fx);
    assert_eq!(fx.git(&["ls-tree", "HEAD", "--", ".mcp.json"]), "");
    fs::remove_file(fx.root.join(".mcp.json")).unwrap();
    // A removal stopped once the branch moved: the index holds Fabrewk's file, which leaves it.
    approved(&fx, "gone.json", declaration_edit(&fx, "playwright", None));
    let blob =
        fx.program("sh", &["-c", "printf '%s' \"$0\" | git hash-object -w --stdin", &generated]).trim().to_owned();
    fx.git(&["update-index", "--add", "--cacheinfo", &format!("100644,{blob},.mcp.json")]);
    sweep(&fx);
    assert_eq!(fx.git(&["ls-files", "--", ".mcp.json"]), "");
}

#[test]
fn f1g_11_f1g_12_f1g_23_f1g_25_f1g_26_values_that_may_not_travel_and_a_need_that_is_no_file() {
    let fx = Fx::new_with("f1g-11b", "published", TOOLS);
    let mut assessed = declaration_edit(&fx, "playwright", Some(MCP));
    assessed["units"][0]["assessment"]["provenance"] = json!("From https://user:fixture-secret@x.example/mcp");
    refused(&fx, &["propose", &chat(&fx, "a.json", assessed)], "ANSWER_INVALID", 1, "es");
    let hidden = skill_edit(&fx, "house-style", Some(&[("SKILL.md", SKILL), (".SKILL.md.tmp", "x")]));
    refused(&fx, &["propose", &chat(&fx, "t.json", hidden)], "ANSWER_INVALID", 1, "es");
    let home = skill_edit(&fx, "house-style", Some(&[("SKILL.md", &format!("{SKILL}Run /home/ana/bin/npx.\n"))]));
    refused(&fx, &["propose", &chat(&fx, "h.json", home)], "ANSWER_INVALID", 1, "es");
    use std::os::unix::fs::PermissionsExt;
    fs::create_dir_all(fx.folder().join("needs/SYNTHETIC_API_TOKEN")).unwrap();
    fs::set_permissions(fx.folder(), fs::Permissions::from_mode(0o700)).unwrap();
    approved(
        &fx,
        "mcp.json",
        declaration_edit(&fx, "playwright", Some(&MCP.replace("[\"node\"]", "[\"SYNTHETIC_API_TOKEN\"]"))),
    );
    assert!(fx.run(&["check", "--json"]).stdout.contains("NEED_MISSING"));
    fs::write(
        fx.folder().join("machine.toml"),
        "[host]\nenvironment = [\"DATABASE_URL=https://user:fixture-secret@db.example/x\"]\n",
    )
    .unwrap();
    let ran = fx.run(&["config", "--json"]);
    assert!(ran.status != 0 && !ran.all().contains("fixture-secret"), "{ran:?}");
}

#[test]
fn f1g_24_an_inline_comment_hides_no_mode() {
    let fx = Fx::new_with("f1g-24", "published", TOOLS);
    approved(
        &fx,
        "frame.json",
        declaration_edit(&fx, "subagents", Some(&FRAME.replace("modes = [\"default\", \"plan\"]\n", ""))),
    );
    let agent = fx.root.join(".claude/agents/reader.md");
    fs::create_dir_all(agent.parent().unwrap()).unwrap();
    fs::write(
        &agent,
        AGENT_FILE.replace("model: sonnet", "model: sonnet\npermissionMode: bypassPermissions # for speed"),
    )
    .unwrap();
    assert_eq!(c15(&fx).len(), 1);
}

// Codex's third review pass of 1g.

#[test]
fn f1g_19_f1g_28_no_seal_behind_any_adoption_s_and_a_proposal_is_its_content_s() {
    let fx = Fx::new("f1g-19b", "published");
    let table =
        "[globals.fixture]\nkind = \"mcp\"\nsource = \"s\"\nversion = \"1\"\ntools = [\"claude\"]\ncommand = [\"x\"]\n";
    let before = fs::read_to_string(fx.domain.join("settings.toml")).unwrap();
    let id = fx.run(&["propose", &chat(&fx, "p.json", declaration_edit(&fx, "fixture", Some(table))), "--json"]).doc()
        ["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let at = fx.events("fermento-xel").pop().unwrap();
    sweep(&fx);
    ok(&fx.run(&["adopt", "--say", SAY]));
    // An ordinary adoption with no seal does not erase the one before.
    let digest = sha256_hex(before.as_bytes());
    forge(&fx, "policy-adopted", json!({"content": before, "digest": digest, "heads": {}, "widened": []}));
    let content = format!("{before}\n{table}");
    let head = sha256_hex(
        &fs::read(fx.domain.join(format!(
            "data/events/fermento-xel/{:06}-{}.json",
            at["seq"].as_u64().unwrap(),
            sha_of_event(&fx, &at)
        )))
        .unwrap(),
    );
    let payload = json!({"content": content, "digest": sha256_hex(content.as_bytes()), "heads": {"fermento-xel": {"seq": at["seq"], "digest": head}}, "widened": ["globals.fixture"], "proposal": id});
    forge(&fx, "policy-adopted", payload);
    replay_refused(&fx);
    // A proposal recorded under an identifier that is not its content's.
    let fx = Fx::new("f1g-28", "published");
    let mut edit = skill_edit(&fx, "house-style", Some(&[("SKILL.md", SKILL)]));
    let id =
        fx.run(&["propose", &chat(&fx, "s.json", edit.clone()), "--json"]).doc()["id"].as_str().unwrap().to_owned();
    edit["units"][0]["assessment"]["provenance"] = json!("Another provenance.");
    use fabrewk_core::record::{Draft, Session};
    let mut payload = json!({"asked": {"text": "Otra.", "lang": "es-MX"}, "id": id});
    for k in ["target", "base", "units", "keys", "result"] {
        payload[k] = edit[k].clone();
    }
    let actor = json!({"kind": "agent", "tool": "claude-code", "provider": "anthropic", "modelRequested": "claude-opus-5-5", "modelObserved": null});
    let policy = sha256_hex(&fs::read(fx.domain.join("settings.toml")).unwrap());
    let d = Draft {
        kind: "proposal-recorded".into(),
        actor,
        policy,
        instance: "SHA256:fixture".into(),
        say: None,
        payload,
    };
    let verifier = fabrewk_core::identity::PolicyVerifier;
    let mut s = Session::begin(&fx.domain, None, &verifier).unwrap();
    let head = s.head("fermento-xel").unwrap();
    s.append("fermento-xel", head.as_ref(), &d, None).unwrap();
    let _ = s.finish(&verifier, &[]);
    replay_refused(&fx);
}

#[test]
fn f1g_24_f1g_37_a_tab_hides_no_mode_and_adopt_refuses_as_the_replay_does() {
    let fx = Fx::new_with("f1g-24b", "published", TOOLS);
    approved(
        &fx,
        "frame.json",
        declaration_edit(&fx, "subagents", Some(&FRAME.replace("modes = [\"default\", \"plan\"]\n", ""))),
    );
    let agent = fx.root.join(".claude/agents/reader.md");
    fs::create_dir_all(agent.parent().unwrap()).unwrap();
    fs::write(
        &agent,
        AGENT_FILE.replace("model: sonnet", "model: sonnet\npermissionMode: bypassPermissions\t# for speed"),
    )
    .unwrap();
    assert_eq!(c15(&fx).len(), 1);
    fs::remove_file(&agent).unwrap();
    // An empty need written out is a change of the declaration as the replay reads it: adopt refuses it, writing nothing.
    approved(&fx, "mcp.json", declaration_edit(&fx, "playwright", Some(&MCP.replace("needs = [\"node\"]\n", ""))));
    let path = fx.domain.join("settings.toml");
    fs::write(
        &path,
        fs::read_to_string(&path).unwrap().replace("[globals.playwright]\n", "[globals.playwright]\nneeds = []\n"),
    )
    .unwrap();
    fx.commit("an empty need written out");
    let kept = fx.snapshot();
    refused(&fx, &["adopt", "--say", SAY], "MOVE_NOT_ALLOWED", 1, "es");
    assert_eq!(fx.snapshot(), kept);
    ok(&fx.run(&["config"]));
}

#[test]
fn f1g_30_f1g_33_f1g_34_f1g_35_f1g_36_what_the_tip_holds_of_a_person_s_or_a_retired_one_s() {
    let fx = Fx::new_with("f1g-30", "published", TOOLS);
    // A skill whose file becomes a folder reaches the tools' copies too.
    approved(&fx, "s1.json", skill_edit(&fx, "house-style", Some(&[("SKILL.md", SKILL), ("examples", "one\n")])));
    approved(
        &fx,
        "s2.json",
        skill_edit(&fx, "house-style", Some(&[("SKILL.md", SKILL), ("examples/one.md", "one\n")])),
    );
    assert_eq!(fs::read_to_string(fx.root.join(".claude/skills/house-style/examples/one.md")).unwrap(), "one\n");
    // A FIFO at a tool's file: the command completes and leaves it.
    approved(&fx, "mcp-2.json", declaration_edit(&fx, "playwright", Some(MCP)));
    fs::remove_file(fx.root.join(".mcp.json")).unwrap();
    fx.program("mkfifo", &[fx.root.join(".mcp.json").to_str().unwrap()]);
    sweep(&fx);
    fs::remove_file(fx.root.join(".mcp.json")).unwrap();
    fx.git(&["checkout", "--", ".mcp.json"]);
    // A retired permanent subagent leaves the tip, its working copy gone before.
    let after: Files = [("AGENT.md".to_owned(), AGENT_FILE.as_bytes().to_vec())].into();
    let unit = json!({"kind": "agent", "name": "reader", "text": null, "assessment": assessment(), "files": [{"path": "AGENT.md", "text": AGENT_FILE}]});
    approved(
        &fx,
        "a1.json",
        json!({"target": "extensions", "base": digest(&Files::new()), "keys": [], "result": digest(&after), "units": [unit.clone()]}),
    );
    fs::remove_file(fx.root.join(".claude/agents/reader.md")).unwrap();
    let mut gone = unit;
    gone["files"] = json!(null);
    approved(
        &fx,
        "a2.json",
        json!({"target": "extensions", "base": digest(&after), "keys": [], "result": digest(&Files::new()), "units": [gone]}),
    );
    assert_eq!(fx.git(&["ls-tree", "HEAD", "--", ".claude/agents/reader.md"]), "");
    // The project file is restored neither through a link nor over a person's staged edit.
    let path = fx.domain.join("settings.toml");
    let before = fs::read_to_string(&path).unwrap();
    approved(&fx, "mcp-3.json", declaration_edit(&fx, "other", Some(&MCP.replace("playwright", "other"))));
    fs::write(&path, before.replace("name = \"fixture\"", "name = \"staged\"")).unwrap();
    fx.git(&["add", ".brewstillery/settings.toml"]);
    fs::write(&path, &before).unwrap();
    sweep(&fx);
    assert!(fx.git(&["show", ":.brewstillery/settings.toml"]).contains("name = \"staged\""));
}

// Codex's fourth review pass of 1g.

#[test]
fn f1g_39_f1g_42_the_project_file_reaches_the_tip_and_a_staged_deletion_is_left() {
    let fx = Fx::new_with("f1g-39", "published", TOOLS);
    let path = fx.domain.join("settings.toml");
    let before = fs::read_to_string(&path).unwrap();
    approved(&fx, "mcp.json", declaration_edit(&fx, "playwright", Some(MCP)));
    let after = fs::read_to_string(&path).unwrap();
    // As a stop after the file is written and before its commit alone leaves it: on disk new, in Git the policy before.
    fs::write(&path, &before).unwrap();
    fx.commit("the policy before in Git");
    fs::write(&path, &after).unwrap();
    sweep(&fx);
    assert_eq!(fx.git(&["show", "HEAD:.brewstillery/settings.toml"]), after.trim_end());
    // A deletion staged by hand of the policy before: the file is not written over it.
    let fx = Fx::new_with("f1g-42", "published", TOOLS);
    let path = fx.domain.join("settings.toml");
    let before = fs::read_to_string(&path).unwrap();
    approved(&fx, "mcp.json", declaration_edit(&fx, "playwright", Some(MCP)));
    fs::write(&path, &before).unwrap();
    fx.commit("the policy before in Git");
    fx.git(&["rm", "-q", "--cached", ".brewstillery/settings.toml"]);
    sweep(&fx);
    assert_eq!(fs::read_to_string(&path).unwrap(), before);
}

#[test]
fn f1g_44_f1g_46_f1g_49_comments_in_items_retired_copies_and_every_subagent_named() {
    let fx = Fx::new_with("f1g-44", "published", TOOLS);
    approved(
        &fx,
        "frame.json",
        declaration_edit(&fx, "subagents", Some(&FRAME.replace("[\"Read\", \"Grep\"]", "[\"Read\"]"))),
    );
    let agent = fx.root.join(".claude/agents/reader.md");
    fs::create_dir_all(agent.parent().unwrap()).unwrap();
    // A list item's comment is no part of it; a quoted value holding `#` is read as nothing it allows.
    fs::write(&agent, AGENT_FILE.replace("tools: Read, Grep", "tools:\n  - Read # it reads")).unwrap();
    assert_eq!(c15(&fx), Vec::<String>::new());
    fs::write(&agent, AGENT_FILE.replace("tools: Read, Grep", "tools: \"Read # Bash\"")).unwrap();
    assert_eq!(c15(&fx).len(), 1);
    // Two beyond the frame: the cut's report names both.
    fs::write(&agent, AGENT_FILE.replace("Read, Grep", "Bash")).unwrap();
    fs::write(
        fx.root.join(".claude/agents/writer.md"),
        AGENT_FILE.replace("name: reader", "name: writer").replace("Read, Grep", "Read").replace("sonnet", "opus"),
    )
    .unwrap();
    fs::write(
        fx.domain.join("FORMULA.md"),
        "# Formula\n\n## Phase 1: the first\n\n### 1a. The first cut\n\n1. Do it.\n",
    )
    .unwrap();
    ok(&fx.run(&["approve", "formula", "--say", SAY]));
    let kept = (fs::read(&agent).unwrap(), fs::read(fx.root.join(".claude/agents/writer.md")).unwrap());
    fs::remove_file(&agent).unwrap();
    fs::remove_file(fx.root.join(".claude/agents/writer.md")).unwrap();
    ok(&fx.run(&["cut", "1a"]));
    fs::write(&agent, &kept.0).unwrap();
    fs::write(fx.root.join(".claude/agents/writer.md"), &kept.1).unwrap();
    let ran = fx.run(&["cut", "1a", "--report", "--json"]);
    let refusals = ran.doc()["refusals"].to_string();
    assert!(ran.status != 0 && refusals.contains("reader.md") && refusals.contains("writer.md"), "{ran:?}");
    fs::remove_file(&agent).unwrap();
    fs::remove_file(fx.root.join(".claude/agents/writer.md")).unwrap();
    // A retired permanent subagent whose copy a stop left: check reports it.
    let after: Files = [("AGENT.md".to_owned(), AGENT_FILE.as_bytes().to_vec())].into();
    let unit = json!({"kind": "agent", "name": "keeper", "text": null, "assessment": assessment(), "files": [{"path": "AGENT.md", "text": AGENT_FILE}]});
    approved(
        &fx,
        "a1.json",
        json!({"target": "extensions", "base": digest(&Files::new()), "keys": [], "result": digest(&after), "units": [unit.clone()]}),
    );
    let mut gone = unit;
    gone["files"] = json!(null);
    approved(
        &fx,
        "a2.json",
        json!({"target": "extensions", "base": digest(&after), "keys": [], "result": digest(&Files::new()), "units": [gone]}),
    );
    fs::create_dir_all(fx.root.join(".claude/agents")).unwrap();
    fs::write(fx.root.join(".claude/agents/keeper.md"), AGENT_FILE).unwrap();
    check_reports(&fx, ".claude/agents/keeper.md");
}

// Codex's fifth review pass of 1g.

#[test]
fn f1g_50_f1g_53_f1g_54_a_quote_in_a_comment_a_retired_copy_at_a_cut_and_a_machine_s_namesake() {
    let fx = Fx::new_with("f1g-50", "published", TOOLS);
    approved(
        &fx,
        "frame.json",
        declaration_edit(&fx, "subagents", Some(&FRAME.replace("[\"Read\", \"Grep\"]", "[\"Read\"]"))),
    );
    let agent = fx.root.join(".claude/agents/reader.md");
    fs::create_dir_all(agent.parent().unwrap()).unwrap();
    fs::write(&agent, AGENT_FILE.replace("tools: Read, Grep", "tools:\n  - Read # \"read only\"")).unwrap();
    assert_eq!(c15(&fx), Vec::<String>::new());
    fs::remove_file(&agent).unwrap();
    // A permanent subagent, retired, its copy left by a stop: the next cut opens, and check reports the copy.
    let after: Files = [("AGENT.md".to_owned(), AGENT_FILE.as_bytes().to_vec())].into();
    let unit = json!({"kind": "agent", "name": "helper", "text": null, "assessment": assessment(), "files": [{"path": "AGENT.md", "text": AGENT_FILE}]});
    approved(
        &fx,
        "a1.json",
        json!({"target": "extensions", "base": digest(&Files::new()), "keys": [], "result": digest(&after), "units": [unit.clone()]}),
    );
    // A machine's own subagent of the same name is warned about.
    fs::create_dir_all(fx.home.join(".claude/agents")).unwrap();
    fs::write(fx.home.join(".claude/agents/helper.md"), "---\nname: helper\ndescription: mine\n---\n").unwrap();
    let own = fx.run(&["check", "--json"]).doc()["own"].to_string();
    assert!(own.contains("\"name\":\"helper\",\"shadows\":true"), "{own}");
    let mut gone = unit;
    gone["files"] = json!(null);
    approved(
        &fx,
        "a2.json",
        json!({"target": "extensions", "base": digest(&after), "keys": [], "result": digest(&Files::new()), "units": [gone]}),
    );
    fs::create_dir_all(fx.root.join(".claude/agents")).unwrap();
    fs::write(fx.root.join(".claude/agents/helper.md"), AGENT_FILE).unwrap();
    fs::write(
        fx.domain.join("FORMULA.md"),
        "# Formula\n\n## Phase 1: the first\n\n### 1a. The first cut\n\n1. Do it.\n",
    )
    .unwrap();
    ok(&fx.run(&["approve", "formula", "--say", SAY]));
    ok(&fx.run(&["cut", "1a"]));
}

#[test]
fn f1g_51_in_its_own_repository_the_domain_s_project_file_reaches_its_branch() {
    let fx = Fx::applied("f1g-51", "own-repository", None);
    let path = fx.domain.join("settings.toml");
    let before = fs::read_to_string(&path).unwrap();
    approved(
        &fx,
        "mcp.json",
        declaration_edit(&fx, "playwright", Some(&MCP.replace("[\"claude\", \"codex\"]", "[\"claude\"]"))),
    );
    let after = fs::read_to_string(&path).unwrap();
    let domain = fx.domain.to_str().unwrap().to_owned();
    // As a stop after the file is written and before its commit alone leaves it.
    fs::write(&path, &before).unwrap();
    fx.git(&["-C", &domain, "commit", "-q", "-am", "the policy before in Git"]);
    fs::write(&path, &after).unwrap();
    fs::write(fx.domain.join("xel/fermento.md"), fermento("\n")).unwrap();
    let answer = fx.root.parent().unwrap().join("answer.json");
    let doc = json!({"agent": serde_json::from_str::<Value>(AGENT).unwrap(), "ideas": []});
    fs::write(&answer, serde_json::to_vec(&doc).unwrap()).unwrap();
    ok(&fx.run(&["sweep", "xel", "--answer", answer.to_str().unwrap()]));
    assert_eq!(fx.git(&["-C", &domain, "show", "HEAD:settings.toml"]), after.trim_end());
}

#[test]
fn f1g_52_a_retired_copy_is_reported_once_its_tool_is_no_longer_adopted() {
    let fx = Fx::new_with("f1g-52", "published", TOOLS);
    let after: Files = [("AGENT.md".to_owned(), AGENT_FILE.as_bytes().to_vec())].into();
    let unit = json!({"kind": "agent", "name": "helper", "text": null, "assessment": assessment(), "files": [{"path": "AGENT.md", "text": AGENT_FILE}]});
    approved(
        &fx,
        "a1.json",
        json!({"target": "extensions", "base": digest(&Files::new()), "keys": [], "result": digest(&after), "units": [unit]}),
    );
    // Claude Code leaves the policy; a stop before the tools' files settle leaves its copy.
    let path = fx.domain.join("settings.toml");
    let text = fs::read_to_string(&path).unwrap();
    fs::write(&path, text.replace("\n[tools.claude]\nadapter = \"claude-code\"\nproviders = [\"anthropic\"]\n", ""))
        .unwrap();
    fx.commit("Claude Code leaves");
    ok(&fx.run(&["adopt", "--say", SAY]));
    fs::create_dir_all(fx.root.join(".claude/agents")).unwrap();
    fs::write(fx.root.join(".claude/agents/helper.md"), AGENT_FILE).unwrap();
    check_reports(&fx, ".claude/agents/helper.md");
}

// Codex's sixth review pass of 1g.

#[test]
fn f1g_55_f1g_60_only_the_bounded_fields_are_read_and_only_as_plain_words() {
    let fx = Fx::new_with("f1g-55", "published", TOOLS);
    approved(
        &fx,
        "frame.json",
        declaration_edit(&fx, "subagents", Some(&FRAME.replace("modes = [\"default\", \"plan\"]\n", ""))),
    );
    let agent = fx.root.join(".claude/agents/reader.md");
    fs::create_dir_all(agent.parent().unwrap()).unwrap();
    // A comment on its own line, and an apostrophe in a field the frame does not bound: inside.
    for inside in ["model: sonnet\n# an 'ordinary' comment", "model: sonnet\ndescription2: x"] {
        let text = AGENT_FILE.replace("model: sonnet", inside).replace("description2: x", "");
        let text = text.replace("Reads widely and reports.", "Review the project's fixtures # ordinary comment");
        fs::write(&agent, text).unwrap();
        assert_eq!(c15(&fx), Vec::<String>::new(), "{inside}");
    }
    // A bounded field quoted, or escaped, is no plain word: beyond.
    for beyond in ["permissionMode: \"by\\u0070assPermissions\"", "model: \"son\\\"net\""] {
        fs::write(
            &agent,
            AGENT_FILE
                .replace("model: sonnet", &format!("model: sonnet\n{beyond}"))
                .replace("model: sonnet\nmodel:", "model:"),
        )
        .unwrap();
        assert_eq!(c15(&fx).len(), 1, "{beyond}");
    }
}

#[test]
fn f1g_56_a_machine_s_subagent_is_named_by_its_frontmatter() {
    let fx = Fx::new_with("f1g-56", "published", TOOLS);
    let after: Files = [("AGENT.md".to_owned(), AGENT_FILE.as_bytes().to_vec())].into();
    let unit = json!({"kind": "agent", "name": "reviewer", "text": null, "assessment": assessment(), "files": [{"path": "AGENT.md", "text": AGENT_FILE}]});
    approved(
        &fx,
        "a.json",
        json!({"target": "extensions", "base": digest(&Files::new()), "keys": [], "result": digest(&after), "units": [unit]}),
    );
    fs::create_dir_all(fx.home.join(".claude/agents")).unwrap();
    fs::write(fx.home.join(".claude/agents/renamed.md"), "---\nname: reviewer\ndescription: mine\n---\n").unwrap();
    let own = fx.run(&["check", "--json"]).doc()["own"].to_string();
    assert!(own.contains("\"name\":\"reviewer\",\"shadows\":true"), "{own}");
}

#[test]
fn f1g_57_f1g_58_f1g_59_a_tool_no_longer_adopted_leaves_nothing_unseen() {
    let fx = Fx::new_with("f1g-57", "published", TOOLS);
    approved(
        &fx,
        "mcp.json",
        declaration_edit(&fx, "playwright", Some(&MCP.replace("[\"claude\", \"codex\"]", "[\"codex\"]"))),
    );
    approved(
        &fx,
        "mcp-2.json",
        declaration_edit(
            &fx,
            "other",
            Some(&MCP.replace("playwright", "other").replace("[\"claude\", \"codex\"]", "[\"claude\"]")),
        ),
    );
    let generated = fs::read_to_string(fx.root.join(".mcp.json")).unwrap();
    // A phase's subagent stands, and Claude Code leaves the policy (its declaration first).
    approved(&fx, "gone.json", declaration_edit(&fx, "other", None));
    fs::create_dir_all(fx.root.join(".claude/agents")).unwrap();
    fs::write(fx.root.join(".claude/agents/reader.md"), AGENT_FILE).unwrap();
    let path = fx.domain.join("settings.toml");
    let text = fs::read_to_string(&path).unwrap();
    let text = text.replace("\n[tools.claude]\nadapter = \"claude-code\"\nproviders = [\"anthropic\"]\n", "");
    fs::write(&path, text).unwrap();
    fx.commit("Claude Code leaves");
    ok(&fx.run(&["adopt", "--say", SAY]));
    // A stop before the files settle leaves Fabrewk's .mcp.json: check reports it.
    fs::write(fx.root.join(".mcp.json"), &generated).unwrap();
    check_reports(&fx, ".mcp.json");
    fs::remove_file(fx.root.join(".mcp.json")).unwrap();
    // A FIFO in the agents' folder: check completes.
    fx.program("mkfifo", &[fx.root.join(".claude/agents/leftover.md").to_str().unwrap()]);
    let _ = fx.run(&["check", "--json"]);
    fs::remove_file(fx.root.join(".claude/agents/leftover.md")).unwrap();
    // The phase's subagent of the tool no longer adopted still stands: no cut opens beside it.
    fs::write(
        fx.domain.join("FORMULA.md"),
        "# Formula\n\n## Phase 1: the first\n\n### 1a. The first cut\n\n1. Do it.\n",
    )
    .unwrap();
    ok(&fx.run(&["approve", "formula", "--say", SAY]));
    refused(&fx, &["cut", "1a"], "SUBAGENT_OUTSIDE", 1, "es");
}

// Codex's seventh review pass of 1g.

#[test]
fn f1g_61_f1g_62_aliases_empty_items_lists_of_one_and_a_key_like_the_end_stand_beyond() {
    let fx = Fx::new_with("f1g-61", "published", TOOLS);
    approved(
        &fx,
        "frame.json",
        declaration_edit(
            &fx,
            "subagents",
            Some(
                &FRAME
                    .replace("[\"Read\", \"Grep\"]", "[\"Read\"]")
                    .replace("[\"default\", \"plan\"]", "[\"default\"]"),
            ),
        ),
    );
    let agent = fx.root.join(".claude/agents/reader.md");
    fs::create_dir_all(agent.parent().unwrap()).unwrap();
    for (from, to) in [
        ("tools: Read, Grep", "tools: Read\ndisallowedTools: *anchor"),
        ("tools: Read, Grep", "tools: [Read,,Read]"),
        ("tools: Read, Grep", "tools: Read\npermissionMode: [default, bypassPermissions]"),
        ("tools: Read, Grep", "tools: Read\n---extra: ignored\npermissionMode: bypassPermissions"),
    ] {
        fs::write(&agent, AGENT_FILE.replace(from, to)).unwrap();
        assert_eq!(c15(&fx).len(), 1, "{to:?}");
    }
}

#[test]
fn f1g_63_f1g_66_f1g_67_a_machine_s_name_read_as_written_no_link_and_no_folder_unlisted() {
    let fx = Fx::new_with("f1g-63", "published", TOOLS);
    let after: Files = [("AGENT.md".to_owned(), AGENT_FILE.as_bytes().to_vec())].into();
    let unit = json!({"kind": "agent", "name": "reviewer", "text": null, "assessment": assessment(), "files": [{"path": "AGENT.md", "text": AGENT_FILE}]});
    approved(
        &fx,
        "a.json",
        json!({"target": "extensions", "base": digest(&Files::new()), "keys": [], "result": digest(&after), "units": [unit]}),
    );
    let home = fx.home.join(".claude/agents");
    fs::create_dir_all(&home).unwrap();
    fs::write(home.join("alternate.md"), "---\r\nname: reviewer # local\r\ndescription: mine\r\n---\r\n").unwrap();
    let own = fx.run(&["check", "--json"]).doc()["own"].to_string();
    assert!(own.contains("\"name\":\"reviewer\",\"shadows\":true"), "{own}");
    // A link there is never opened: its name is the file's.
    fs::remove_file(home.join("alternate.md")).unwrap();
    let target = fx.root.parent().unwrap().join("f1g-66-target.md");
    fs::write(&target, "---\nname: elsewhere\n---\n").unwrap();
    std::os::unix::fs::symlink(&target, home.join("linked.md")).unwrap();
    let own = fx.run(&["check", "--json"]).doc()["own"].to_string();
    assert!(own.contains("\"name\":\"linked\"") && !own.contains("elsewhere"), "{own}");
    // A project's agents folder that cannot be listed hides nothing: no cut opens beside it.
    let folder = fx.root.join(".claude/agents");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("reader.md"), AGENT_FILE).unwrap();
    fs::write(
        fx.domain.join("FORMULA.md"),
        "# Formula\n\n## Phase 1: the first\n\n### 1a. The first cut\n\n1. Do it.\n",
    )
    .unwrap();
    ok(&fx.run(&["approve", "formula", "--say", SAY]));
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o100)).unwrap();
    let ran = fx.run(&["cut", "1a"]);
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(ran.status != 0 && ran.stderr.contains("SUBAGENT_OUTSIDE"), "{ran:?}");
}

#[test]
fn f1g_65_f1g_68_a_bad_sibling_hides_no_stale_copy_and_a_stale_one_is_named_so() {
    let fx = Fx::new_with("f1g-65", "published", TOOLS);
    approved(&fx, "skill.json", skill_edit(&fx, "house-style", Some(&[("SKILL.md", SKILL)])));
    approved(&fx, "hook.json", declaration_edit(&fx, "format", Some(HOOK)));
    let old_hook = fs::read_to_string(fx.root.join(".claude/settings.json")).unwrap();
    approved(
        &fx,
        "hook-2.json",
        declaration_edit(&fx, "format", Some(&HOOK.replace("cargo\", \"fmt", "cargo\", \"clippy"))),
    );
    // A stop before the new hook is written: the file holds Fabrewk's bytes of before, which check calls stale.
    fs::write(fx.root.join(".claude/settings.json"), &old_hook).unwrap();
    let ran = fx.run(&["check", "--json"]);
    assert!(ran.stdout.contains("stale"), "{ran:?}");
    fx.git(&["checkout", "--", ".claude/settings.json"]);
    // A link beside a skill's copy is reported, and hides nothing else.
    std::os::unix::fs::symlink("/etc/hostname", fx.root.join(".claude/skills/house-style/linked")).unwrap();
    let ran = fx.run(&["check", "--json"]);
    assert!(ran.status != 0 && ran.stdout.contains("TOOL_FILE_CHANGED"), "{ran:?}");
}

// Codex's eighth review pass of 1g, carried to 1h's first review pass.

/// A frame that allows the model `sonnet` and the mode `default` alone, adopted.
fn narrow_frame(fx: &Fx, allow: bool) {
    let mut frame =
        FRAME.replace("[\"sonnet\", \"haiku\"]", "[\"sonnet\"]").replace("[\"default\", \"plan\"]", "[\"default\"]");
    if !allow {
        frame = frame.replace("allow = [\"Read\", \"Grep\"]\n", "");
    }
    approved(fx, "frame.json", declaration_edit(fx, "subagents", Some(&frame)));
}

#[test]
fn f1g_70_f1g_71_a_field_of_one_as_a_list_and_an_unclosed_frontmatter_stand_beyond() {
    let fx = Fx::new_with("f1g-70", "published", TOOLS);
    narrow_frame(&fx, true);
    let agent = fx.root.join(".claude/agents/reader.md");
    fs::create_dir_all(agent.parent().unwrap()).unwrap();
    fs::write(&agent, AGENT_FILE.replace("model: sonnet", "model: sonnet\npermissionMode: default")).unwrap();
    assert_eq!(c15(&fx), Vec::<String>::new(), "inside the frame as written");
    for (from, to) in [
        ("model: sonnet", "model: [sonnet]"),
        ("model: sonnet", "model: sonnet\npermissionMode:\n  - default"),
        ("model: sonnet", "model:\n- sonnet"),
        // No line closes the frontmatter (F1G-71).
        ("---\n\nRead", "\nRead"),
    ] {
        fs::write(&agent, AGENT_FILE.replace(from, to)).unwrap();
        assert_eq!(c15(&fx).len(), 1, "{to:?}");
    }
}

#[test]
fn f1g_72_a_lone_cr_names_a_machine_s_subagent_and_puts_a_phase_s_beyond() {
    let fx = Fx::new_with("f1g-72", "published", TOOLS);
    approved(
        &fx,
        "skill.json",
        skill_edit(&fx, "audit", Some(&[("SKILL.md", &SKILL.replace("house-style", "audit"))])),
    );
    let home = fx.home.join(".claude/agents");
    fs::create_dir_all(&home).unwrap();
    fs::write(home.join("old-name.md"), "---\rname: audit # local copy\rdescription: mine\r---\r").unwrap();
    let own = fx.run(&["check", "--json"]).doc()["own"].to_string();
    assert!(own.contains("\"name\":\"audit\",\"shadows\":true") && !own.contains("old-name"), "{own}");
    narrow_frame(&fx, true);
    let agent = fx.root.join(".claude/agents/reader.md");
    fs::create_dir_all(agent.parent().unwrap()).unwrap();
    fs::write(&agent, AGENT_FILE.replace('\n', "\r")).unwrap();
    assert_eq!(c15(&fx).len(), 1);
    fs::write(&agent, AGENT_FILE.replace('\n', "\r\n")).unwrap();
    assert_eq!(c15(&fx), Vec::<String>::new(), "CRLF is read as written");
}

#[test]
fn f1g_73_a_link_at_the_tool_s_user_folder_is_never_read_through() {
    let fx = Fx::new_with("f1g-73", "published", TOOLS);
    let elsewhere = fx.root.parent().unwrap().join("f1g-73-claude");
    fs::create_dir_all(elsewhere.join("agents")).unwrap();
    fs::write(elsewhere.join("agents/example.md"), "---\nname: through-the-link\n---\n").unwrap();
    std::os::unix::fs::symlink(&elsewhere, fx.home.join(".claude")).unwrap();
    let own = fx.run(&["check", "--json"]).doc()["own"].to_string();
    assert!(own.contains("\"name\":\"example\"") && !own.contains("through-the-link"), "{own}");
}

#[test]
fn f1g_74_a_folder_on_the_way_that_cannot_be_looked_at_opens_no_cut() {
    let fx = Fx::new_with("f1g-74", "published", TOOLS);
    let folder = fx.root.join(".claude/agents");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("reader.md"), AGENT_FILE).unwrap();
    fs::write(
        fx.domain.join("FORMULA.md"),
        "# Formula\n\n## Phase 1: the first\n\n### 1a. The first cut\n\n1. Do it.\n",
    )
    .unwrap();
    ok(&fx.run(&["approve", "formula", "--say", SAY]));
    use std::os::unix::fs::PermissionsExt;
    let parent = fx.root.join(".claude");
    let mode = fs::metadata(&parent).unwrap().permissions().mode();
    fs::set_permissions(&parent, fs::Permissions::from_mode(0o600)).unwrap();
    let ran = fx.run(&["cut", "1a"]);
    fs::set_permissions(&parent, fs::Permissions::from_mode(mode)).unwrap();
    assert!(ran.status != 0 && ran.stderr.contains("SUBAGENT_OUTSIDE"), "{ran:?}");
}

#[test]
fn f1g_75_a_bad_entry_beside_a_stale_copy_hides_neither() {
    let fx = Fx::new_with("f1g-75", "published", TOOLS);
    approved(
        &fx,
        "skill.json",
        skill_edit(&fx, "audit", Some(&[("SKILL.md", &SKILL.replace("house-style", "audit"))])),
    );
    let copy = fx.root.join(".claude/skills/audit/SKILL.md");
    let generated = fs::read(&copy).unwrap();
    let path = fx.domain.join("settings.toml");
    let text = fs::read_to_string(&path).unwrap();
    fs::write(&path, text.replace("\n[tools.claude]\nadapter = \"claude-code\"\nproviders = [\"anthropic\"]\n", ""))
        .unwrap();
    fx.commit("Claude Code leaves");
    ok(&fx.run(&["adopt", "--say", SAY]));
    // What a stopped command leaves: Fabrewk's copy of before, and a dangling link beside it.
    fs::create_dir_all(copy.parent().unwrap()).unwrap();
    fs::write(&copy, &generated).unwrap();
    std::os::unix::fs::symlink(fx.root.join("nowhere"), fx.root.join(".claude/skills/dangling")).unwrap();
    let ran = fx.run(&["check", "--json"]);
    assert!(ran.stdout.contains("dangling") && ran.stdout.contains("the record no longer gives it"), "{ran:?}");
}

#[test]
fn f1g_76_an_indented_mapping_stands_beyond() {
    let fx = Fx::new_with("f1g-76", "published", TOOLS);
    narrow_frame(&fx, false);
    let agent = fx.root.join(".claude/agents/reader.md");
    fs::create_dir_all(agent.parent().unwrap()).unwrap();
    fs::write(&agent, "---\n  name: reader\n  description: d\n  model: opus\n  unfamiliar: value\n---\n").unwrap();
    assert_eq!(c15(&fx).len(), 1);
}

#[test]
fn f1g_77_a_machine_s_subagent_bearing_a_permanent_one_s_declared_name_is_warned_about() {
    let fx = Fx::new_with("f1g-77", "published", TOOLS);
    let text = AGENT_FILE.replace("name: reader", "name: release-audit");
    let after: Files = [("AGENT.md".to_owned(), text.as_bytes().to_vec())].into();
    let unit = json!({"kind": "agent", "name": "release-helper", "text": null, "assessment": assessment(), "files": [{"path": "AGENT.md", "text": text}]});
    approved(
        &fx,
        "a.json",
        json!({"target": "extensions", "base": digest(&Files::new()), "keys": [], "result": digest(&after), "units": [unit]}),
    );
    fs::create_dir_all(fx.home.join(".claude/agents")).unwrap();
    fs::write(fx.home.join(".claude/agents/other.md"), "---\nname: release-audit\ndescription: mine\n---\n").unwrap();
    let own = fx.run(&["check", "--json"]).doc()["own"].to_string();
    assert!(own.contains("\"name\":\"release-audit\",\"shadows\":true"), "{own}");
}

#[test]
fn f1g_78_config_shows_the_machine_s_skills() {
    let fx = Fx::new_with("f1g-78", "published", TOOLS);
    let skill = fx.home.join(".claude/skills/local-probe-skill");
    fs::create_dir_all(&skill).unwrap();
    fs::write(skill.join("SKILL.md"), "---\nname: local-probe-skill\ndescription: mine\n---\n").unwrap();
    let ran = fx.run(&["config", "--json"]);
    assert!(ran.doc()["skills"].to_string().contains("local-probe-skill"), "{ran:?}");
    assert!(fx.run(&["config"]).stdout.contains("local-probe-skill"));
}

/// The catalogue a profile names: a tool and its provider, without models or profiles.
const CATALOGUE: &str = "\n[tools.claude]\nadapter = \"claude-code\"\nproviders = [\"anthropic\"]\n\n[providers.anthropic]\nallowed = true\n";
const OPUS: &str = "[models.opus]\nprovider = \"anthropic\"\nid = \"claude-opus-5-5\"\nefforts = [\"high\"]\n";
const BUILD: &str =
    "[profiles.build]\nkind = \"build\"\ntool = \"claude\"\nmodel = \"opus\"\neffort = \"high\"\nchecks = [\"rust\"]\n";
const REVIEW: &str = "[profiles.review]\nkind = \"review\"\ntool = \"claude\"\nmodel = \"opus\"\neffort = \"high\"\n";
const RUST: &str = "[checks.rust]\ncommand = [\"sh\", \"tools/cell-tests.sh\"]\nminutes = 60\ntools = [\"sh\"]\nreads = [\".cargo/registry\"]\n";

/// Formula 1h point 2: a model, the profiles and a check the phases name, each declared in the project file by a proposal from
/// the chat that a maestro's signed approval writes and adopts, its widenings named; `config` shows them from the
/// policy in force. A declaration's table is a global extension's, a model's, a profile's or a check's, and its header
/// is it.
#[test]
fn formula_1h_2_profiles_and_checks_are_declared_by_a_signed_approval_and_config_shows_them() {
    let fx = Fx::new_with("profiles", "published", CATALOGUE);
    approved(&fx, "opus.json", table_edit(&fx, Some("models"), "opus", Some(OPUS)));
    let rust = approved(&fx, "rust.json", table_edit(&fx, Some("checks"), "rust", Some(RUST)));
    approved(&fx, "build.json", table_edit(&fx, Some("profiles"), "build", Some(BUILD)));
    approved(&fx, "review.json", table_edit(&fx, Some("profiles"), "review", Some(REVIEW)));
    // Each is an adoption that names its proposal and what it widens (a new table, by its path), its file committed
    // alone.
    let adoptions: Vec<Value> = fx.events("project").into_iter().filter(|e| e["kind"] == "policy-adopted").collect();
    let first = adoptions.iter().find(|e| e["payload"]["proposal"] == rust.as_str()).unwrap();
    let widened: Vec<&str> = first["payload"]["widened"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert_eq!(widened, ["checks.rust"], "{first}");
    let (message, names) = last_commit(&fx, 1);
    assert!(message.starts_with("extensions: proposal "), "{message}");
    assert_eq!(names, [".brewstillery/settings.toml"]);
    let text = fs::read_to_string(fx.domain.join("settings.toml")).unwrap();
    assert!([OPUS, BUILD, REVIEW, RUST].iter().all(|t| text.contains(t)), "{text}");
    ok(&fx.run(&["check"]));
    // `config` shows both profiles and the check, from the policy in force.
    let doc = fx.run(&["config", "--json"]).doc();
    let from_policy = |key: &str| {
        let values = doc["values"].as_array().unwrap();
        values
            .iter()
            .any(|v| v["key"] == key && v["source"] == "project" && v["from"].as_str().is_some_and(|f| f.len() == 64))
    };
    for key in [
        "models.opus.id",
        "profiles.build.model",
        "profiles.review.model",
        "profiles.build.checks",
        "checks.rust.reads",
    ] {
        assert!(from_policy(key), "{key}: {doc}");
    }
    // The answer shows the proposal's table by its path.
    ok(&fx.run(&["propose", &chat(&fx, "review-2.json", table_edit(&fx, Some("profiles"), "review", None))]));
    fs::write(fx.domain.join("xel/fermento.md"), fermento("\n")).unwrap();
    let answer = fx.root.parent().unwrap().join("answer.json");
    let doc = json!({"agent": serde_json::from_str::<Value>(AGENT).unwrap(), "ideas": []});
    fs::write(&answer, serde_json::to_vec(&doc).unwrap()).unwrap();
    ok(&fx.run(&["sweep", "xel", "--answer", answer.to_str().unwrap()]));
    let zone = fs::read_to_string(fx.domain.join("xel/fermento.md")).unwrap();
    assert!(zone.contains("La declaración de profiles.review se quita del archivo del proyecto."), "{zone}");
    // A table outside the four, a header that is not the unit's table, and a table on a skill are refused.
    let mut other = table_edit(&fx, Some("profiles"), "build", Some(BUILD));
    other["units"][0]["table"] = json!("maintainers");
    let mut mismatched = table_edit(&fx, Some("checks"), "build", Some(BUILD));
    mismatched["units"][0]["table"] = json!("checks");
    let mut skill = skill_edit(&fx, "house-style", Some(&[("SKILL.md", SKILL)]));
    skill["units"][0]["table"] = json!("profiles");
    for (n, edit) in [other, mismatched, skill].into_iter().enumerate() {
        let ran = fx.run(&["propose", &chat(&fx, &format!("bad-{n}.json"), edit), "--json"]);
        assert_ne!(ran.status, 0, "{n}: {ran:?}");
    }
}

/// A declared check's read folders are held to a new policy's forms when its approval would sign the policy, as when a
/// maestro adopts one: a folder out of the home, or one with a NUL byte, is refused and nothing is written (F1H-30).
#[test]
fn f1h_30_a_declared_check_s_read_folder_out_of_its_form_is_refused_when_approved() {
    let fx = Fx::new_with("declared-reads", "published", CATALOGUE);
    let before = fs::read_to_string(fx.domain.join("settings.toml")).unwrap();
    let adoptions = || fx.events("project").into_iter().filter(|e| e["kind"] == "policy-adopted").count();
    let adopted = adoptions();
    for (n, folder) in ["../store", "cache\\u0000registry"].into_iter().enumerate() {
        let table = format!("[checks.c{n}]\ncommand = [\"true\"]\nminutes = 1\nreads = [\"{folder}\"]\n");
        let edit = table_edit(&fx, Some("checks"), &format!("c{n}"), Some(&table));
        let ran = fx.run(&["propose", &chat(&fx, &format!("c{n}.json"), edit), "--json"]);
        assert_eq!(ran.status, 0, "{ran:?}");
        let id = ran.doc()["id"].as_str().unwrap().to_owned();
        let ran = fx.run(&["approve", &id, "--say", SAY, "--json"]);
        let found = format!("checks.c{n}.reads (line");
        assert!(ran.status != 0 && ran.stdout.contains("SETTINGS_INVALID") && ran.stdout.contains(&found), "{ran:?}");
    }
    assert_eq!(fs::read_to_string(fx.domain.join("settings.toml")).unwrap(), before);
    assert_eq!(adoptions(), adopted);
}
