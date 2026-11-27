//! The project's global extensions (formula 1g points 1 and 2; alambique section 2, 6.38): the skills of
//! `.brewstillery/skills/`, each pinned to the digest of the files a maestro approved, and the declarations of the
//! project file's `globals` tables; the edit that proposes one, what approving it writes, and the replay's and
//! `check`'s hold on both. A declaration's approval is an adoption of the project file that names its proposal.

use crate::adapter::{Adapter, Global};
use crate::alambique::Doc;
use crate::code::{Code, Error, io_at, refuse};
use crate::fermento::Proposal;
use crate::record::{Event, Replay, Repo, committed, sha256_hex, staged, subject_digest};
use crate::settings::{self, Level, Policy};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The folder of the skills, in the domain.
pub const SKILLS: &str = "skills";

/// The folder in the domain of a unit's kind: a permanent subagent's (formula 1g point 8), or a skill's. In the record a
/// skill or a subagent is named by its folder and its name, `skills/<name>` or `agents/<name>`.
pub fn folder(kind: &str) -> &'static str {
    if kind == "agent" { "agents" } else { SKILLS }
}

/// The project file as a declaration's approval writes it (formula 1g point 2): it starts from the policy in force.
pub const SETTINGS: Doc = Doc {
    file: "settings.toml",
    stream: "project",
    missing: Code::SettingsInvalid,
    changed: Code::ProposalStale,
    unapproved: Code::PolicyPending,
};

/// The skills' folder, as a skill's approval writes in it (formula 1g point 2).
pub const SKILLS_DOC: Doc = Doc {
    file: SKILLS,
    stream: "project",
    missing: Code::SkillChanged,
    changed: Code::ProposalStale,
    unapproved: Code::SkillChanged,
};

/// A skill's files: each path under its folder, and its bytes.
pub type Files = BTreeMap<String, Vec<u8>>;

fn changed(path: &Path, why: impl Into<String>) -> Error {
    refuse(Code::SkillChanged, Some(path), why)
}

/// The digest of a skill's files: that of the canonical map of each path to its bytes' SHA-256 (the empty map's for
/// none, which a removal gives).
pub fn digest(files: &Files) -> String {
    let map: Map<String, Value> = files.iter().map(|(p, b)| (p.clone(), json!(sha256_hex(b)))).collect();
    subject_digest(&Value::Object(map)).unwrap_or_default()
}

/// A path a skill may hold: relative, each part a plain name of letters, digits, `.`, `_` and `-`, not `.` or `..`.
pub fn plain(path: &str) -> bool {
    let part = |p: &str| {
        p != "." && p != ".." && !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    };
    path.len() <= 255 && path.split('/').all(part)
}

/// The files of skill `name` as they stand in the domain, none when its folder is absent: regular files only, none
/// reached through a link and each at a plain path; anything else is `SKILL_CHANGED`.
pub fn on_disk(domain: &Path, name: &str) -> Result<Files, Error> {
    files_in(domain, &format!("{SKILLS}/{name}"), Code::SkillChanged)
}

/// The files under `base/rel`, as [`on_disk`] reads a skill's, refused with `code`.
fn files_in(base: &Path, rel: &str, code: Code) -> Result<Files, Error> {
    let changed = |path: &Path, why: &str| refuse(code, Some(path), why.to_owned());
    let root = base.join(rel);
    let mut out = Files::new();
    match std::fs::symlink_metadata(&root) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(out),
        Err(e) => return Err(io_at(&root)(e)),
        Ok(m) if !m.is_dir() || !crate::code::unlinked(base, rel) => {
            return Err(changed(&root, "not a folder, or reached through a link"));
        }
        Ok(_) => {}
    }
    let mut stack = vec![String::new()];
    while let Some(rel) = stack.pop() {
        let dir = root.join(&rel);
        for entry in std::fs::read_dir(&dir).map_err(io_at(&dir))? {
            let entry = entry.map_err(io_at(&dir))?;
            let name = entry.file_name().into_string().unwrap_or_default();
            let path = if rel.is_empty() { name } else { format!("{rel}/{name}") };
            let (kind, at) = (entry.file_type().map_err(io_at(&entry.path()))?, entry.path());
            match () {
                _ if !plain(&path) => return Err(changed(&at, "a name a skill may not hold")),
                _ if kind.is_dir() => stack.push(path),
                _ if kind.is_file() => _ = out.insert(path, std::fs::read(&at).map_err(io_at(&at))?),
                _ => return Err(changed(&at, "neither a regular file nor a folder")),
            }
        }
    }
    Ok(out)
}

/// Skill `name`'s folder is the version that digests to `before`, and, with a `repo` (a mode that commits), each of its
/// files is so in the record branch's tip and the person's index, which a commit of its files alone would otherwise
/// overwrite; else `PROPOSAL_STALE`.
pub fn unchanged(domain: &Path, repo: Option<&Repo>, before: &str, name: &str) -> Result<(), Error> {
    let files = files_in(domain, name, Code::SkillChanged)?;
    let at = domain.join(name);
    if digest(&files) != before {
        return Err(refuse(
            Code::ProposalStale,
            Some(&at),
            "the skill's folder is not the version the approval starts from",
        ));
    }
    for (path, bytes) in files.iter().filter(|_| repo.is_some()) {
        let rel = PathBuf::from(name).join(path);
        let repo = repo.expect("filtered");
        if [committed(repo, &rel)?, staged(repo, &rel)?].iter().any(|h| h.as_deref() != Some(bytes.as_slice())) {
            return Err(refuse(
                Code::ProposalStale,
                Some(&at.join(path)),
                "the last commit or the index holds another text",
            ));
        }
    }
    Ok(())
}

/// Writes skill `name`'s `files` and takes away its `removed` ones, and the folders they leave empty: the absolute
/// paths written and those removed, for the commit that holds them alone.
pub fn write(
    domain: &Path,
    name: &str,
    files: &Files,
    removed: &[String],
) -> Result<(Vec<PathBuf>, Vec<PathBuf>), Error> {
    let root = domain.join(name);
    let gone: Vec<PathBuf> = removed.iter().map(|p| root.join(p)).collect();
    for path in &gone {
        std::fs::remove_file(path).map_err(io_at(path))?;
        for dir in path.ancestors().skip(1).take_while(|d| d.starts_with(&root)) {
            if std::fs::remove_dir(dir).is_err() {
                break;
            }
        }
    }
    let mut written = Vec::new();
    for (path, bytes) in files {
        let at = root.join(path);
        let dir = at.parent().unwrap_or(&root);
        std::fs::create_dir_all(dir).map_err(io_at(dir))?;
        crate::record::write_atomic(&at, bytes)?;
        written.push(at);
    }
    Ok((written, gone))
}

/// Each approved skill's files, by name, as its approval's proposal gives them: the record's, never the folder's.
pub fn approved_skills(record: &Replay) -> BTreeMap<String, Files> {
    let strip = |(k, v): (String, Files)| Some((k.strip_prefix("skills/")?.to_owned(), v));
    approved(record).into_iter().filter_map(strip).collect()
}

/// Each approved skill's and permanent subagent's files, by its folder and name.
fn approved(record: &Replay) -> BTreeMap<String, Files> {
    let (all, mut out) = (crate::fermento::proposals(record).unwrap_or_default(), BTreeMap::new());
    let incorporated =
        record.streams.get("project").into_iter().flatten().filter(|e| e.kind == "proposal-incorporated");
    for p in incorporated.map(|e| &e.value["payload"]) {
        let (name, id) = (p["name"].as_str().unwrap_or_default(), p["id"].as_str().unwrap_or_default());
        let listed = all.get(id).map(|q| &q.payload["units"][0]["files"]).and_then(Value::as_array);
        let file = |f: &Value| {
            (f["path"].as_str().unwrap_or_default().to_owned(), f["text"].as_str().unwrap_or_default().into())
        };
        let files: Files = listed.into_iter().flatten().map(file).collect();
        // Before the permanent subagents, a skill's approval named it alone.
        let name = if name.contains('/') { name.to_owned() } else { format!("{SKILLS}/{name}") };
        let name = name.as_str();
        match files.is_empty() {
            true => _ = out.remove(name),
            false => _ = out.insert(name.to_owned(), files),
        }
    }
    out
}

/// The declarations of the policy in force, each with the tools it names.
fn declared(policy: &Policy) -> Vec<(Global, Vec<String>)> {
    use settings::Val;
    let tables = policy.settings.tables.keys().filter_map(|t| t.strip_prefix("globals.")).filter(|n| !n.contains('.'));
    let get =
        |name: &str, key: &str| policy.settings.values.get(&format!("globals.{name}.{key}")).map(|e| e.value.clone());
    let text = |v: Option<Val>| if let Some(Val::Str(s)) = v { Some(s) } else { None };
    let list = |v: Option<Val>| if let Some(Val::List(l)) = v { l } else { Vec::new() };
    let one = |name: &str| {
        let g = Global {
            name: name.to_owned(),
            kind: text(get(name, "kind")).unwrap_or_default(),
            command: list(get(name, "command")),
            url: text(get(name, "url")),
            event: text(get(name, "event")),
            matcher: text(get(name, "matcher")),
        };
        (g, list(get(name, "tools")))
    };
    tables.map(one).collect()
}

/// The tools' files by their path from the repository's root, and the extensions a tool cannot load from one: each with
/// the tool and the catalogue's key `loads.<why>`.
pub type ToolFiles = (BTreeMap<String, Vec<u8>>, Vec<(String, String, &'static str)>);

/// What the tools load the project's global extensions from (formula 1g point 3): every file by its path from the
/// repository's root, each approved skill's under each adopted tool's skills folder and what each adapter writes for
/// the MCP servers and hooks naming its tool; and each extension a tool cannot load from a file, with the tool and the
/// catalogue's key `loads.<why>`. All from the record, the policy in force and the skills approved.
pub fn loads(record: &Replay, adapters: &[&Adapter]) -> ToolFiles {
    let (mut files, mut cannot) = (BTreeMap::new(), Vec::new());
    let Some(policy) = settings::in_force(record).ok().flatten() else { return (files, cannot) };
    let (skills, declared) = (approved(record), declared(&policy));
    let tools: Vec<&str> = policy.settings.tables.keys().filter_map(|t| t.strip_prefix("tools.")).collect();
    for tool in &tools {
        let name = policy.settings.values.get(&format!("tools.{tool}.adapter")).map(|e| &e.value);
        let adapter =
            adapters.iter().find(|a| name == Some(&settings::Val::Str(a.program.adapter.unwrap_or_default().into())));
        let Some(a) = adapter else { continue };
        for (rel, held) in &skills {
            match (rel.strip_prefix("skills/"), rel.strip_prefix("agents/"), a.project_agents) {
                (Some(skill), ..) => {
                    files.extend(held.iter().map(|(p, b)| (format!("{}/{skill}/{p}", a.project_skills), b.clone())))
                }
                (_, Some(agent), Some(dir)) => {
                    files.extend(held.get("AGENT.md").map(|b| (format!("{dir}/{agent}.md"), b.clone())))
                }
                (_, Some(agent), None) => cannot.push((agent.to_owned(), (*tool).to_owned(), "agent")),
                _ => {}
            }
        }
        let mut mine = Vec::new();
        for (g, _) in declared.iter().filter(|(_, t)| t.iter().any(|t| t == tool)) {
            let why = match g.kind.as_str() {
                "mcp" if !g.command.is_empty() || g.url.is_some() => None,
                "hook" if g.event.is_some() && !g.command.is_empty() => None,
                "mcp" | "hook" => Some("incomplete"),
                "plugin" => Some("plugin"),
                "subagents" => continue,
                _ => Some("machine"),
            };
            match why {
                None => mine.push(g.clone()),
                Some(why) => cannot.push((g.name.clone(), (*tool).to_owned(), why)),
            }
        }
        let l = (a.loads)(&mine);
        files.extend(l.files);
        cannot.extend(l.cannot.into_iter().map(|(n, why)| (n, (*tool).to_owned(), why)));
    }
    for (g, named) in &declared {
        cannot
            .extend(named.iter().filter(|t| !tools.contains(&t.as_str())).map(|t| (g.name.clone(), t.clone(), "tool")));
    }
    (files, cannot)
}

/// Writes under `root` the tools' files `after` gives, and takes away those only `before` gave, each only where the
/// file is absent or is what `before` gave, so that none changed by hand or not Fabrewk's is touched, and none
/// reached through a link: the absolute paths written and those removed, for the record commit.
pub fn write_loads(
    root: &Path,
    before: &BTreeMap<String, Vec<u8>>,
    after: &BTreeMap<String, Vec<u8>>,
) -> Result<(Vec<PathBuf>, Vec<PathBuf>), Error> {
    let (mut written, mut removed) = (Vec::new(), Vec::new());
    let disk = |rel: &str| {
        let at = root.join(rel);
        let plain = std::fs::symlink_metadata(&at).is_ok_and(|m| m.is_file());
        (crate::code::unlinked(root, rel), if plain { std::fs::read(&at).ok() } else { None }, at)
    };
    for (rel, bytes) in after {
        let (unlinked, now, at) = disk(rel);
        let ours = now.is_none() && std::fs::symlink_metadata(&at).is_err() || now.as_ref() == before.get(rel);
        if unlinked && ours && now.as_ref() != Some(bytes) {
            let dir = at.parent().unwrap_or(root);
            std::fs::create_dir_all(dir).map_err(io_at(dir))?;
            crate::record::write_atomic(&at, bytes)?;
            written.push(at);
        }
    }
    for (rel, bytes) in before.iter().filter(|(rel, _)| !after.contains_key(*rel)) {
        let (unlinked, now, at) = disk(rel);
        if unlinked && now.as_ref() == Some(bytes) {
            std::fs::remove_file(&at).map_err(io_at(&at))?;
            for dir in at.ancestors().skip(1).take_while(|d| *d != root) {
                if std::fs::remove_dir(dir).is_err() {
                    break;
                }
            }
            removed.push(at);
        }
    }
    Ok((written, removed))
}

/// C7 for the tools' files (formula 1g point 3): each is what Fabrewk writes from the record, and each adopted tool's
/// skills folder holds only the approved skills' files; anything else is `TOOL_FILE_CHANGED`.
pub fn check_loads(root: &Path, record: &Replay, adapters: &[&Adapter]) -> Vec<Error> {
    let bad = |rel: &str, why: &str| refuse(Code::ToolFileChanged, Some(&root.join(rel)), why.to_owned());
    let (files, _) = loads(record, adapters);
    let mut out = Vec::new();
    for (rel, bytes) in &files {
        let at = root.join(rel);
        let now = std::fs::symlink_metadata(&at).ok().filter(|m| m.is_file()).and_then(|_| std::fs::read(&at).ok());
        match now {
            _ if !crate::code::unlinked(root, rel) => out.push(bad(rel, "reached through a link")),
            None => out.push(bad(rel, "missing: the next command that writes writes it")),
            Some(now) if now != *bytes => out.push(bad(rel, "changed by hand, or not written by Fabrewk")),
            Some(_) => {}
        }
    }
    let folders: BTreeSet<&str> = adapters.iter().map(|a| a.project_skills).collect();
    for folder in folders.into_iter().filter(|f| files.keys().any(|k| k.starts_with(&format!("{f}/")))) {
        match files_in(root, folder, Code::ToolFileChanged) {
            Ok(found) => out.extend(
                found
                    .keys()
                    .map(|p| format!("{folder}/{p}"))
                    .filter(|p| !files.contains_key(p))
                    .map(|p| bad(&p, "not a file of an approved skill")),
            ),
            Err(e) => out.push(e),
        }
    }
    out
}

/// Each phase subagent the adopted tools hold (formula 1g point 8): its path from the root, its digest, and the bound
/// it is beyond, the catalogue's key `bound.<why>`: what its file alone puts outside, no frame adopted for its tool (a
/// global extension of kind `subagents` naming it), a tool not in the frame's `allow`, a model not in its `models`, a
/// mode not in its `modes`, or a skill no maestro approved. A list the frame leaves out bounds nothing.
pub fn subagents(record: &Replay, adapters: &[&Adapter], root: &Path) -> Vec<(String, String, Option<&'static str>)> {
    let Some(policy) = settings::in_force(record).ok().flatten() else { return Vec::new() };
    let (skills, declared) = (approved_skills(record), declared(&policy));
    let list =
        |name: &str, key: &str| match policy.settings.values.get(&format!("globals.{name}.{key}")).map(|e| &e.value) {
            Some(settings::Val::List(l)) => Some(l.clone()),
            _ => None,
        };
    let mut out = Vec::new();
    for tool in policy.settings.tables.keys().filter_map(|t| t.strip_prefix("tools.")) {
        let name = policy.settings.values.get(&format!("tools.{tool}.adapter")).map(|e| &e.value);
        let mine = |a: &&&Adapter| name == Some(&settings::Val::Str(a.program.adapter.unwrap_or_default().into()));
        let Some(a) = adapters.iter().find(mine) else { continue };
        let frame =
            declared.iter().find(|(g, t)| g.kind == "subagents" && t.iter().any(|t| t == tool)).map(|(g, _)| &g.name);
        let permanent = loads(record, adapters).0;
        for agent in (a.agents)(root).into_iter().filter(|g| !permanent.contains_key(&g.path)) {
            let beyond = |key: &str, have: &[String]| {
                frame.and_then(|f| list(f, key)).is_some_and(|l| have.iter().any(|h| !l.contains(h)))
            };
            let one = |v: &Option<String>| v.iter().cloned().collect::<Vec<_>>();
            let bound = agent.outside.or(match frame {
                None => Some("frame"),
                Some(_) if beyond("allow", &agent.tools) => Some("tools"),
                Some(_) if beyond("models", &one(&agent.model)) => Some("model"),
                Some(_) if beyond("modes", &one(&agent.mode)) => Some("mode"),
                Some(_) if agent.skills.iter().any(|s| !skills.contains_key(s)) => Some("extension"),
                Some(_) => None,
            });
            out.push((agent.path, sha256_hex(&agent.bytes), bound));
        }
    }
    out
}

/// C15 and a cut's report (formula 1g point 8): each phase subagent beyond its frame, `SUBAGENT_OUTSIDE` naming the bound.
pub fn outside(record: &Replay, adapters: &[&Adapter], root: &Path) -> Vec<Error> {
    let words = |b: &'static str| -> &'static str {
        match b {
            "field" => "a field the adapter does not know, or no frontmatter",
            "extension" => "an extension no maestro approved: servers or hooks of its own, or a skill not approved",
            "bypass" => "a mode that skips the tool's confirmations",
            "frame" => "no frame: the project file adopts no global extension of kind subagents for its tool",
            b => b,
        }
    };
    let beyond = subagents(record, adapters, root).into_iter().filter_map(|(p, _, b)| Some((p, b?)));
    beyond
        .map(|(p, b)| refuse(Code::SubagentOutside, Some(&root.join(&p)), format!("beyond the frame: {}", words(b))))
        .collect()
}

/// C14 (formula 1g point 5): each need of the global extensions in force, by its name: an environment variable (a name
/// of capitals, digits and `_`) set and not empty, which this machine puts in the tool's store or its own; or a program
/// found in `PATH`. Only whether it is there is read: no value is kept or shown. Each one this machine lacks is
/// `NEED_MISSING`.
pub fn needs(record: &Replay, path: Option<&std::ffi::OsStr>) -> Vec<Error> {
    let Some(policy) = settings::in_force(record).ok().flatten() else { return Vec::new() };
    let variable = |n: &str| n.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_');
    let mut out = Vec::new();
    for (key, entry) in
        policy.settings.values.iter().filter(|(k, _)| k.starts_with("globals.") && k.ends_with(".needs"))
    {
        let settings::Val::List(names) = &entry.value else { continue };
        for n in names {
            let (met, what) = match variable(n) {
                true => (std::env::var_os(n).is_some_and(|v| !v.is_empty()), "an environment variable"),
                false => (crate::detect::search(path, n).is_some(), "a program in PATH"),
            };
            if !met {
                let table = &key[..key.len() - ".needs".len()];
                out.push(refuse(Code::NeedMissing, None, format!("{table} needs {n}, {what} this machine lacks")));
            }
        }
    }
    out
}

/// The extensions this machine's tools load from outside the project, by tool (formula 1g point 4): each found, whether
/// it bears the name of a global extension, and what of the project's rules it contradicts. Shown, never touched.
pub fn machine(record: Option<&Replay>, adapters: &[&Adapter], home: Option<&Path>, root: &Path) -> Value {
    let policy = record.and_then(|r| settings::in_force(r).ok().flatten());
    let mut globals: BTreeSet<String> = policy.iter().flat_map(declared).map(|(g, _)| g.name).collect();
    globals.extend(record.map(approved_skills).unwrap_or_default().into_keys());
    let tools = adapters.iter().map(|a| {
        let found = home.and_then(|h| (a.own)(h, root));
        let each = |o: &crate::adapter::Own| {
            json!({"kind": o.kind, "name": crate::fermento::one_line(&o.name), "shadows": globals.contains(&o.name),
                   "contradicts": o.contradicts})
        };
        json!({"tool": a.program.executable, "listed": found.is_some(), "found": found.iter().flatten().map(each).collect::<Vec<_>>()})
    });
    json!(tools.collect::<Vec<_>>())
}

/// [`machine`] for the person running the command, from their `HOME`.
pub fn installed(record: Option<&Replay>, adapters: &[&Adapter], root: &Path) -> Value {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    machine(record, adapters, home.as_deref(), root)
}

/// [`machine`] in `lang`, for `check`, `status` and `config`.
pub fn machine_text(lang: &str, v: &Value) -> String {
    let t = |key: &str, params: &[(&str, &str)]| crate::cli::say(lang, &format!("own.{key}"), params);
    let mut out = format!("{}\n", t("title", &[]));
    for tool in v.as_array().into_iter().flatten() {
        let (name, found) =
            (tool["tool"].as_str().unwrap_or_default(), tool["found"].as_array().cloned().unwrap_or_default());
        let listed: Vec<String> = found
            .iter()
            .map(|f| format!("{} {}", f["kind"].as_str().unwrap_or_default(), f["name"].as_str().unwrap_or_default()))
            .collect();
        out += &match (tool["listed"] == true, listed.is_empty()) {
            (false, _) => format!("- {}\n", t("unknown", &[("tool", name)])),
            (true, true) => format!("- {}\n", t("none", &[("tool", name)])),
            (true, false) => format!("- {name}: {}\n", listed.join(", ")),
        };
        for f in &found {
            let (kind, own) = (f["kind"].as_str().unwrap_or_default(), f["name"].as_str().unwrap_or_default());
            if f["shadows"] == true {
                out += &format!("  - {}\n", t("shadow", &[("tool", name), ("kind", kind), ("name", own)]));
            }
            if let Some(why) = f["contradicts"].as_str() {
                out += &format!("  - {}\n", t(why, &[("tool", name), ("name", own)]));
            }
        }
    }
    out
}

/// The digest each skill was last approved at, by name; one an approval removed is not listed.
pub fn pins(record: &Replay) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let incorporated =
        record.streams.get("project").into_iter().flatten().filter(|e| e.kind == "proposal-incorporated");
    for p in incorporated.map(|e| &e.value["payload"]) {
        let (name, result) = (p["name"].as_str().unwrap_or_default(), p["result"].as_str().unwrap_or_default());
        let name = if name.contains('/') { name.to_owned() } else { format!("{SKILLS}/{name}") };
        match result == digest(&Files::new()) {
            true => _ = out.remove(&name),
            false => _ = out.insert(name, result.to_owned()),
        }
    }
    out
}

/// C7 for the skills (formula 1g point 1): each folder of `skills/` is one a maestro approved, as approved, and each
/// approved one is there; every other case is `SKILL_CHANGED`.
pub fn check(record: &Replay, domain: &Path) -> Vec<Error> {
    let pins = pins(record);
    let mut names: Vec<String> = pins.keys().cloned().collect();
    for dir in [SKILLS, "agents"] {
        let entries = std::fs::read_dir(domain.join(dir)).into_iter().flatten().flatten();
        let found = entries.filter_map(|e| e.file_name().into_string().ok()).map(|n| format!("{dir}/{n}"));
        names.extend(found.filter(|n| !pins.contains_key(n)));
    }
    let mut out = Vec::new();
    for name in names {
        let at = domain.join(&name);
        let why = match (pins.get(&name), files_in(domain, &name, Code::SkillChanged)) {
            (_, Err(e)) => {
                out.push(e);
                continue;
            }
            (None, _) => "a skill no maestro approved",
            (Some(_), Ok(f)) if f.is_empty() => "an approved skill whose folder is gone",
            (Some(pin), Ok(f)) if digest(&f) != *pin => "a skill that differs from the version a maestro approved",
            _ => continue,
        };
        out.push(changed(&at, why));
    }
    out
}

/// The project file's text with the table `globals.<name>` replaced by `table` (its header and keys as the proposal
/// writes them), added at the end when absent, or removed with `None`. The table runs from its header to the last line
/// before the next header that is neither blank nor a comment.
pub fn declare(text: &str, settings: &settings::Settings, name: &str, table: Option<&str>) -> String {
    let path = format!("globals.{name}");
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let mut out: String = match settings.tables.get(&path) {
        Some(&header) => {
            let next = settings.tables.values().copied().filter(|l| *l > header).min().unwrap_or(lines.len() + 1);
            let body = |l: &&str| !l.trim().is_empty() && !l.trim_start().starts_with('#');
            let end = (header..next).rev().find(|l| lines.get(l - 1).is_some_and(body)).unwrap_or(header);
            let rest = lines[end..].concat();
            lines[..header - 1].concat() + rest.trim_start_matches('\n')
        }
        None => text.to_owned(),
    };
    if let Some(table) = table {
        if !out.is_empty() && !out.ends_with("\n\n") {
            out += if out.ends_with('\n') { "\n" } else { "\n\n" };
        }
        out += table.trim_end_matches('\n');
        out.push('\n');
    }
    out
}

/// What approving an extension's proposal writes (formula 1g point 2): a skill's files, with those of the version
/// before that it no longer holds, or the project file's new text, which the approval adopts.
pub enum Approval {
    Skill { name: String, files: Files, removed: Vec<String> },
    Declaration { name: String, text: String, settings: settings::Settings },
}

impl Approval {
    /// The digest the approval gives: the skill's new files', or the project file's.
    pub fn result(&self) -> String {
        match self {
            Approval::Skill { files, .. } => digest(files),
            Approval::Declaration { text, .. } => sha256_hex(text.as_bytes()),
        }
    }
}

/// The approval of `p`, a proposal of the target `extensions`, from the domain as it stands: a skill's folder must be
/// what the proposal starts from, and the project file must be the policy in force, which it starts from; anything else
/// is `PROPOSAL_STALE`. A declaration whose project file does not validate, or changes another table, is refused too.
pub fn approval(domain: &Path, policy: &Policy, p: &Proposal) -> Result<Approval, Vec<Error>> {
    let stale = |why: &str| vec![refuse(Code::ProposalStale, None, why.to_owned())];
    let u = &p.payload["units"][0];
    let (name, base) =
        (u["name"].as_str().unwrap_or_default().to_owned(), p.payload["base"].as_str().unwrap_or_default());
    if u["kind"] != "declaration" {
        let name = format!("{}/{name}", folder(u["kind"].as_str().unwrap_or_default()));
        let current = files_in(domain, &name, Code::SkillChanged).map_err(|e| vec![e])?;
        if digest(&current) != base {
            return Err(stale("the skill's folder is not the version the proposal starts from"));
        }
        let file = |f: &Value| {
            (f["path"].as_str().unwrap_or_default().to_owned(), f["text"].as_str().unwrap_or_default().into())
        };
        let files: Files = u["files"].as_array().into_iter().flatten().map(file).collect();
        let removed = current.keys().filter(|k| !files.contains_key(*k)).cloned().collect();
        return Ok(Approval::Skill { name, files, removed });
    }
    let path = domain.join("settings.toml");
    let (text, _) = settings::read_text(&path, Level::Project)?;
    if sha256_hex(text.as_bytes()) != policy.digest || policy.digest != base {
        return Err(stale("the project file is not the policy in force the proposal starts from"));
    }
    let new = declare(&text, &policy.settings, &name, u["text"].as_str());
    let parsed = settings::parse(&path, &new, Level::Project)?;
    let table = format!("globals.{name}");
    let other = settings::changes(&policy.settings, &parsed)
        .into_iter()
        .find(|c| c.key != table && !c.key.starts_with(&format!("{table}.")));
    if let Some(c) = other {
        let why = format!("the declaration changes {}, which is not the table globals.{name}", c.place());
        return Err(vec![refuse(Code::SettingsInvalid, Some(&path), why)]);
    }
    Ok(Approval::Declaration { name, text: new, settings: parsed })
}

/// The replay's hold on the extensions' approvals (formula 1g point 2): in the stream `project`, each skill's
/// incorporation is a proposal for that skill, from the digest last pinned for it, with its result; each adoption that
/// names a proposal is one for a declaration, from the policy it replaces, with its result.
pub fn validate(record: &Replay, proposals: &BTreeMap<String, Proposal>) -> Vec<Error> {
    let bad = |e: &Event, why: &str| refuse(Code::RecordTransitionInvalid, Some(&e.path), why.to_owned());
    let (mut pins, mut policy, mut errors) = (BTreeMap::<String, String>::new(), None::<String>, Vec::new());
    for e in record.streams.get("project").into_iter().flatten() {
        let p = &e.value["payload"];
        let q = p
            .get(if e.kind == "policy-adopted" { "proposal" } else { "id" })
            .and_then(|id| proposals.get(id.as_str()?));
        let unit = q.map(|q| (&q.payload, &q.payload["units"][0]));
        let empty = digest(&Files::new());
        match (e.kind.as_str(), unit) {
            ("policy-adopted", None) if p.get("proposal").is_none() => {}
            ("policy-adopted", Some((q, u)))
                if u["kind"] == "declaration"
                    && q["base"].as_str() == policy.as_deref()
                    && q["result"] == p["digest"] => {}
            ("proposal-incorporated", Some((q, u))) => {
                let kind = u["kind"].as_str().unwrap_or_default();
                let name = format!("{}/{}", folder(kind), u["name"].as_str().unwrap_or_default());
                let from = pins.get(&name).unwrap_or(&empty);
                let right = kind != "declaration"
                    && p["name"] == name.as_str()
                    && q["base"] == from.as_str()
                    && q["result"] == p["result"];
                if !right {
                    errors
                        .push(bad(e, "a skill's approval starts from the version last approved and gives its result"));
                }
                pins.insert(name, p["result"].as_str().unwrap_or_default().to_owned());
            }
            ("policy-adopted" | "proposal-incorporated", _) => {
                errors.push(bad(e, "an extension's approval names a proposal for it, from the text it replaces"));
            }
            _ => {}
        }
        if e.kind == "policy-adopted" {
            policy = p["digest"].as_str().map(str::to_owned);
        }
    }
    errors
}
