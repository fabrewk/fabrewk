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
        // Not hidden, as the writer's temporary files are (F1G-23).
        !p.starts_with('.') && !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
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
    let (files, mut errors) = scan(base, rel, code);
    if errors.is_empty() { Ok(files) } else { Err(errors.swap_remove(0)) }
}

/// The files under `base/rel` that [`files_in`] would read, and each entry it would refuse: one bad entry hides no
/// other file, so a check reports both it and what the others show (F1G-75).
fn scan(base: &Path, rel: &str, code: Code) -> (Files, Vec<Error>) {
    let changed = |path: &Path, why: &str| refuse(code, Some(path), why.to_owned());
    let root = base.join(rel);
    let (mut out, mut errors) = (Files::new(), Vec::new());
    // A link on the way is refused before an absent folder is taken for none (F1G-7).
    if !crate::code::unlinked(base, rel) {
        return (out, vec![changed(&root, "reached through a link")]);
    }
    match std::fs::symlink_metadata(&root) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return (out, errors),
        Err(e) => return (out, vec![io_at(&root)(e)]),
        Ok(m) if !m.is_dir() || !crate::code::unlinked(base, rel) => {
            return (out, vec![changed(&root, "not a folder, or reached through a link")]);
        }
        Ok(_) => {}
    }
    let mut stack = vec![String::new()];
    while let Some(rel) = stack.pop() {
        let dir = root.join(&rel);
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) => {
                errors.push(io_at(&dir)(e));
                continue;
            }
        };
        for entry in entries {
            let entry = match entry {
                Ok(entry) => entry,
                Err(e) => {
                    errors.push(io_at(&dir)(e));
                    continue;
                }
            };
            let name = entry.file_name().into_string().unwrap_or_default();
            let path = if rel.is_empty() { name } else { format!("{rel}/{name}") };
            let at = entry.path();
            let kind = match entry.file_type() {
                Ok(kind) => kind,
                Err(e) => {
                    errors.push(io_at(&at)(e));
                    continue;
                }
            };
            match () {
                _ if !plain(&path) => errors.push(changed(&at, "a name a skill may not hold")),
                _ if kind.is_dir() => stack.push(path),
                _ if kind.is_file() => match std::fs::read(&at) {
                    Ok(bytes) => _ = out.insert(path, bytes),
                    Err(e) => errors.push(io_at(&at)(e)),
                },
                _ => errors.push(changed(&at, "neither a regular file nor a folder")),
            }
        }
    }
    (out, errors)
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
        crate::record::write_atomic_via(&at, bytes, &domain.join("local/tmp"))?;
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
    // Each adapter once, for every tool it drives: two tools of one adapter write one set of files (F1G-9).
    for (a, mine_tools) in adopted(&policy, adapters) {
        let named = |t: &[String]| t.iter().find(|t| mine_tools.contains(t)).cloned();
        for (rel, held) in &skills {
            match (rel.strip_prefix("skills/"), rel.strip_prefix("agents/"), a.project_agents) {
                (Some(skill), ..) => {
                    files.extend(held.iter().map(|(p, b)| (format!("{}/{skill}/{p}", a.project_skills), b.clone())))
                }
                (_, Some(agent), Some(dir)) => {
                    files.extend(held.get("AGENT.md").map(|b| (format!("{dir}/{agent}.md"), b.clone())))
                }
                (_, Some(agent), None) => cannot.push((agent.to_owned(), mine_tools[0].clone(), "agent")),
                _ => {}
            }
        }
        let mut mine = Vec::new();
        for (g, tool) in declared.iter().filter_map(|(g, t)| Some((g, named(t)?))) {
            let why = match g.kind.as_str() {
                "mcp" if !g.command.is_empty() || g.url.is_some() => None,
                "hook" if g.event.is_some() && !g.command.is_empty() => None,
                "mcp" | "hook" => Some("incomplete"),
                "plugin" => Some("plugin"),
                "subagents" => continue,
                _ => Some("machine"),
            };
            match why {
                None => mine.push((g.clone(), tool)),
                Some(why) => cannot.push((g.name.clone(), tool, why)),
            }
        }
        let l = (a.loads)(&mine.iter().map(|m| m.0.clone()).collect::<Vec<_>>());
        files.extend(l.files);
        let tool_of = |n: &str| mine.iter().find(|m| m.0.name == n).map(|m| m.1.clone()).unwrap_or_default();
        cannot.extend(l.cannot.into_iter().map(|(n, why)| (n.clone(), tool_of(&n), why)));
    }
    for (g, named) in &declared {
        cannot
            .extend(named.iter().filter(|t| !tools.contains(&t.as_str())).map(|t| (g.name.clone(), t.clone(), "tool")));
    }
    (files, cannot)
}

/// Each adapter the policy's tools name, with those tools' names, in order.
fn adopted<'a>(policy: &Policy, adapters: &[&'a Adapter]) -> Vec<(&'a Adapter, Vec<String>)> {
    let mut out: Vec<(&Adapter, Vec<String>)> = Vec::new();
    for tool in policy.settings.tables.keys().filter_map(|t| t.strip_prefix("tools.")) {
        let name = policy.settings.values.get(&format!("tools.{tool}.adapter")).map(|e| &e.value);
        let mine = |a: &&&Adapter| name == Some(&settings::Val::Str(a.program.adapter.unwrap_or_default().into()));
        let Some(a) = adapters.iter().find(mine) else { continue };
        match out.iter_mut().find(|(b, _)| std::ptr::eq(*b, *a)) {
            Some((_, tools)) => tools.push(tool.to_owned()),
            None => out.push((a, vec![tool.to_owned()])),
        }
    }
    out
}

/// What Git holds at a path from the root, the index's and the record branch's tip's, each `None` where it holds none or
/// the mode keeps no repository; a read that fails is an error.
pub type Index<'a> = &'a dyn Fn(&str) -> Result<(Option<Vec<u8>>, Option<Vec<u8>>), Error>;

/// The paths Git holds under some places, absolute, the index's and the tip's.
pub type Tracked<'a> = &'a dyn Fn(&[PathBuf]) -> Result<Vec<PathBuf>, Error>;

/// Every digest Fabrewk gave each file in some state of the record, by its path from the root: a file whose bytes are
/// none of these is not Fabrewk's (F1G-4, F1G-6, F1G-21, F1G-22).
pub type Known = BTreeMap<String, BTreeSet<String>>;

/// The files the record gives under the root: the tools' files, and the approved skills' and subagents' in the domain,
/// `domain` being its path from the root.
pub fn given(record: &Replay, adapters: &[&Adapter], domain: &str) -> BTreeMap<String, Vec<u8>> {
    let mut out = loads(record, adapters).0;
    for (rel, held) in approved(record) {
        out.extend(held.into_iter().map(|(p, b)| (format!("{domain}/{rel}/{p}"), b)));
    }
    out
}

/// [`given`] at each event of the stream `project`, by digest.
pub fn known(record: &Replay, adapters: &[&Adapter], domain: &str) -> Known {
    let mut out = Known::new();
    for n in 0..=record.streams.get("project").map_or(0, Vec::len) {
        let at = |(k, v): (&String, &Vec<Event>)| (k.clone(), if k == "project" { v[..n].to_vec() } else { v.clone() });
        let state = Replay { streams: record.streams.iter().map(at).collect() };
        for (rel, bytes) in given(&state, adapters, domain) {
            out.entry(rel).or_default().insert(sha256_hex(&bytes));
        }
    }
    out
}

/// Writes under `root` the files `after` gives, and takes away those it no longer gives, each only where the file is
/// absent or Fabrewk's (`known`), so that none changed by hand or not Fabrewk's is touched, none reached through a link
/// (F1G-7), and each written through a temporary file in `tmp`, never beside it (F1G-8): the absolute paths written and
/// those removed, for the record commit.
pub fn write_loads(
    (root, tmp): (&Path, &Path),
    known: &Known,
    after: &BTreeMap<String, Vec<u8>>,
) -> Result<(Vec<PathBuf>, Vec<PathBuf>), Error> {
    let (mut written, mut removed) = (Vec::new(), Vec::new());
    let disk = |rel: &str| {
        let (at, unlinked) = (root.join(rel), crate::code::unlinked(root, rel));
        let plain = unlinked && std::fs::symlink_metadata(&at).is_ok_and(|m| m.is_file());
        let absent = unlinked && std::fs::symlink_metadata(&at).is_err();
        let now = if plain { std::fs::read(&at).ok() } else { None };
        (absent || plain && ours(known, rel, &now), now, at)
    };
    // What is given no more goes first, so that a file a folder replaces is gone before the folder is made (F1G-33).
    for rel in known.keys().filter(|rel| !after.contains_key(*rel)) {
        let (mine, now, at) = disk(rel);
        if mine && now.is_some() {
            std::fs::remove_file(&at).map_err(io_at(&at))?;
            for dir in at.ancestors().skip(1).take_while(|d| *d != root) {
                if std::fs::remove_dir(dir).is_err() {
                    break;
                }
            }
            removed.push(at);
        }
    }
    for (rel, bytes) in after {
        let (mine, now, at) = disk(rel);
        if mine && now.as_ref() != Some(bytes) {
            let dir = at.parent().unwrap_or(root);
            std::fs::create_dir_all(dir).map_err(io_at(dir))?;
            crate::record::write_atomic_via(&at, bytes, tmp)?;
            written.push(at);
        }
    }
    Ok((written, removed))
}

/// What a record commit in the published mode takes besides its events (formula 1g point 3): every file the record
/// gives where it so stands on disk, a regular file reached through no link (F1G-7, F1G-36); and each path the tip or
/// the index holds under the domain's folders and the tools' places, Fabrewk's by its content in both, gone from disk
/// and given no more. These
/// files are Fabrewk's alone: no version a person stages there is kept. A read of Git that fails is the command's
/// failure, never an absent entry (F1G-31).
pub fn settled(
    (root, domain): (&Path, &str),
    adapters: &[&Adapter],
    (known, after): (&Known, &BTreeMap<String, Vec<u8>>),
    (index, tracked): (Index, Tracked),
) -> Result<(Vec<PathBuf>, Vec<PathBuf>), Error> {
    let regular = |rel: &str| {
        let ok =
            crate::code::unlinked(root, rel) && std::fs::symlink_metadata(root.join(rel)).is_ok_and(|m| m.is_file());
        if ok { std::fs::read(root.join(rel)).ok() } else { None }
    };
    let present = after.iter().filter(|(rel, b)| regular(rel).as_ref() == Some(*b)).map(|(rel, _)| root.join(rel));
    let mut places: Vec<PathBuf> = [SKILLS, "agents"].iter().map(|d| root.join(domain).join(d)).collect();
    for a in adapters {
        places.extend(
            [a.project_skills].into_iter().chain(a.project_agents).chain(a.owned.iter().copied()).map(|p| root.join(p)),
        );
    }
    let mut gone = Vec::new();
    for p in tracked(&places)? {
        let rel = p.strip_prefix(root).ok().and_then(Path::to_str).unwrap_or_default();
        let (staged, head) = index(rel)?;
        // Fabrewk's in the tip and the index: a stopped removal's leftover leaves both (F1G-5, F1G-22).
        if !after.contains_key(rel)
            && std::fs::symlink_metadata(&p).is_err()
            && ours(known, rel, &staged)
            && ours(known, rel, &head)
        {
            gone.push(p);
        }
    }
    Ok((present.collect(), gone))
}

/// Whether `bytes`, if any, are what the record gave `rel` in some state.
pub fn ours(known: &Known, rel: &str, bytes: &Option<Vec<u8>>) -> bool {
    bytes.as_ref().is_none_or(|b| known.get(rel).is_some_and(|k| k.contains(&sha256_hex(b))))
}

/// The project file, written again as the policy in force when the last adoption approved a declaration and the file
/// is still the policy before it, as an approval stopped before the file leaves it (F1G-4): its path, when written.
pub fn restore_policy(
    record: &Replay,
    domain: &Path,
    (tmp, index, published): (&Path, Index, bool),
) -> Result<Option<PathBuf>, Error> {
    let adoptions: Vec<&Value> = record
        .streams
        .get("project")
        .into_iter()
        .flatten()
        .filter(|e| e.kind == "policy-adopted")
        .map(|e| &e.value["payload"])
        .collect();
    let path = domain.join("settings.toml");
    match adoptions[..] {
        // Its file regular, through no link; in the mode that publishes, Git's index and tip the policy before exactly,
        // a staged deletion none of it (F1G-35, F1G-42).
        [.., before, last] if last.get("proposal").is_some() && crate::code::unlinked(domain, "settings.toml") => {
            let (old, new) =
                (before["content"].as_str().unwrap_or_default(), last["content"].as_str().unwrap_or_default());
            let now =
                std::fs::symlink_metadata(&path).ok().filter(|m| m.is_file()).and_then(|_| std::fs::read(&path).ok());
            let (staged, head) = index(".brewstillery/settings.toml")?;
            let held = |x: &Option<Vec<u8>>| if published { x.as_deref() == Some(old.as_bytes()) } else { x.is_none() };
            match now.as_deref() {
                Some(n) if n == old.as_bytes() && held(&staged) && held(&head) => {
                    crate::record::write_atomic_via(&path, new.as_bytes(), tmp)?;
                    Ok(Some(path))
                }
                // Written, and its commit alone stopped: the record commit takes it (F1G-39).
                Some(n) if n == new.as_bytes() && published && held(&staged) && held(&head) => Ok(Some(path)),
                _ => Ok(None),
            }
        }
        _ => Ok(None),
    }
}

/// C7 for the tools' files (formula 1g point 3): each is what Fabrewk writes from the record, each adopted tool's
/// skills folder holds only the approved skills' files, and a file Fabrewk owns that the record does not give stands
/// nowhere (F1G-10); anything else is `TOOL_FILE_CHANGED`.
pub fn check_loads((root, domain): (&Path, &str), record: &Replay, adapters: &[&Adapter]) -> Vec<Error> {
    let bad = |rel: &str, why: &str| refuse(Code::ToolFileChanged, Some(&root.join(rel)), why.to_owned());
    let (files, _) = loads(record, adapters);
    let (mut out, history) = (Vec::new(), known(record, adapters, domain));
    for (rel, bytes) in &files {
        let at = root.join(rel);
        let unlinked = crate::code::unlinked(root, rel);
        let now = std::fs::symlink_metadata(&at)
            .ok()
            .filter(|m| unlinked && m.is_file())
            .and_then(|_| std::fs::read(&at).ok());
        match now {
            _ if !unlinked => out.push(bad(rel, "reached through a link")),
            None => out.push(bad(rel, "missing: the next command that writes writes it")),
            Some(now) if now != *bytes && ours(&history, rel, &Some(now.clone())) => {
                out.push(bad(rel, "stale: Fabrewk's of before, which the next command that writes writes again"))
            }
            Some(now) if now != *bytes => out.push(bad(rel, "changed by hand, or not written by Fabrewk")),
            Some(_) => {}
        }
    }
    let policy = settings::in_force(record).ok().flatten();
    let known = known(record, adapters, domain);
    let regular = |rel: &str| {
        let ok =
            crate::code::unlinked(root, rel) && std::fs::symlink_metadata(root.join(rel)).is_ok_and(|m| m.is_file());
        if ok { std::fs::read(root.join(rel)).ok() } else { None }
    };
    // Fabrewk's own, which the loop below reports as left, is no foreign file.
    let mine = |rel: &str| ours(&known, rel, &regular(rel)) && regular(rel).is_some();
    for (a, _) in policy.as_ref().map(|p| adopted(p, adapters)).unwrap_or_default() {
        let owned = a
            .owned
            .iter()
            .filter(|o| !files.contains_key(**o) && std::fs::symlink_metadata(root.join(o)).is_ok() && !mine(o));
        out.extend(owned.map(|o| bad(o, "not written by Fabrewk: the record gives no such file")));
        // Its bad entries are reported by the loop below, which every adapter goes through.
        let (found, _) = scan(root, a.project_skills, Code::ToolFileChanged);
        out.extend(
            found
                .keys()
                .map(|p| format!("{}/{p}", a.project_skills))
                .filter(|p| !files.contains_key(p) && !mine(p))
                .map(|p| bad(&p, "not a file of an approved skill")),
        );
    }
    // A file Fabrewk wrote that the record no longer gives, whatever tool is adopted now: a retired permanent
    // subagent's copy, a tool's file or skill copy left by a stop (F1G-46, F1G-52, F1G-57); read only when regular
    // (F1G-58).
    for a in adapters {
        let agents = a
            .project_agents
            .iter()
            .flat_map(|d| crate::adapter::stems(&root.join(d), "md").into_iter().map(move |n| format!("{d}/{n}.md")));
        // A bad entry is reported, never taken for no skill at all (F1G-65), and hides none beside it (F1G-75).
        let (found, errors) = scan(root, a.project_skills, Code::ToolFileChanged);
        out.extend(errors);
        let skills: Vec<String> = found.into_keys().map(|p| format!("{}/{p}", a.project_skills)).collect();
        for rel in agents.chain(skills).chain(a.owned.iter().map(|o| (*o).to_owned())) {
            let held = regular(&rel);
            if !files.contains_key(&rel) && held.is_some() && ours(&known, &rel, &held) {
                out.push(bad(&rel, "written by Fabrewk, and the record no longer gives it"));
            }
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
    let (mut out, adopted) = (Vec::new(), adopted(&policy, adapters));
    // Every adapter's folder: a phase's subagent of a tool no longer adopted still stands, with no frame (F1G-59).
    for a in adapters {
        let tools = adopted.iter().find(|(b, _)| std::ptr::eq(*b, *a)).map(|(_, t)| t.clone()).unwrap_or_default();
        let frame = declared
            .iter()
            .find(|(g, t)| g.kind == "subagents" && t.iter().any(|t| tools.contains(t)))
            .map(|(g, _)| &g.name);
        let (permanent, written) = (loads(record, adapters).0, known(record, adapters, ".brewstillery"));
        // A permanent one is the file Fabrewk writes, byte for byte; another at its place is a phase's (F1G-14). A
        // retired one's copy is Fabrewk's to take away, which check reports, never a phase's (F1G-53).
        let phase = |g: &crate::adapter::Agent| {
            permanent.get(&g.path) != Some(&g.bytes) && !ours(&written, &g.path, &Some(g.bytes.clone()))
        };
        for agent in (a.agents)(root).into_iter().filter(phase) {
            let beyond = |key: &str, have: &[String]| {
                frame.and_then(|f| list(f, key)).is_some_and(|l| have.iter().any(|h| !l.contains(h)))
            };
            let one = |v: &Option<String>| v.iter().cloned().collect::<Vec<_>>();
            let bound = agent.outside.or(match frame {
                None => Some("frame"),
                // No tools named is every tool its parent has (F1G-13).
                Some(f) if beyond("allow", &agent.tools) || agent.tools.is_empty() && list(f, "allow").is_some() => {
                    Some("tools")
                }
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
pub fn needs(record: &Replay, path: Option<&std::ffi::OsStr>, folder: Option<&Path>) -> Vec<Error> {
    let Some(policy) = settings::in_force(record).ok().flatten() else { return Vec::new() };
    let variable = |n: &str| n.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_');
    let mut out = Vec::new();
    for (key, entry) in
        policy.settings.values.iter().filter(|(k, _)| k.starts_with("globals.") && k.ends_with(".needs"))
    {
        let settings::Val::List(names) = &entry.value else { continue };
        for n in names {
            let (met, what) = match variable(n) {
                // Or a file of its name in the private folder's `needs/`, which Fabrewk never opens (F1G-12).
                true => {
                    let held = folder
                        .is_some_and(|f| std::fs::symlink_metadata(f.join("needs").join(n)).is_ok_and(|m| m.is_file()));
                    (held || std::env::var_os(n).is_some_and(|v| !v.is_empty()), "an environment variable")
                }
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
    // And the permanent subagents', by the proposal's name (F1G-54) and by the one their file declares, which the
    // tool goes by (F1G-77).
    for (key, files) in record.map(approved).unwrap_or_default() {
        let Some(name) = key.strip_prefix("agents/") else { continue };
        globals.insert(name.to_owned());
        let declared = files.values().filter_map(|b| crate::adapter::declared_name(b));
        globals.extend(declared);
    }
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

/// The tables a declaration may hold (formula 1g point 2, 1h point 2): a global extension's, a model's, a profile's or
/// a check's.
pub const TABLES: [&str; 4] = ["globals", "models", "profiles", "checks"];

/// The table a declaration's unit names, `<table>.<name>`; its `table`, absent, is `globals`.
pub fn table(u: &Value) -> String {
    format!("{}.{}", u["table"].as_str().unwrap_or("globals"), u["name"].as_str().unwrap_or_default())
}

/// The project file's text with the table `path` (`<table>.<name>`) replaced by `table` (its header and keys as the proposal
/// writes them), added at the end when absent, or removed with `None`. The table runs from its header to the last line
/// before the next header that is neither blank nor a comment.
pub fn declare(text: &str, settings: &settings::Settings, path: &str, table: Option<&str>) -> String {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let mut out: String = match settings.tables.get(path) {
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
    let table = table(u);
    let new = declare(&text, &policy.settings, &table, u["text"].as_str());
    let parsed = settings::parse(&path, &new, Level::Project)?;
    let unformed = settings::new_forms(&path, &parsed);
    if !unformed.is_empty() {
        return Err(unformed);
    }
    let other = settings::changes(&policy.settings, &parsed)
        .into_iter()
        .find(|c| c.key != table && !c.key.starts_with(&format!("{table}.")));
    if let Some(c) = other {
        let why = format!("the declaration changes {}, which is not the table {table}", c.place());
        return Err(vec![refuse(Code::SettingsInvalid, Some(&path), why)]);
    }
    Ok(Approval::Declaration { name, text: new, settings: parsed })
}

/// Whether an adoption's content changes a global extension of `before`'s: only a proposal's approval may (F1G-20).
pub fn globals_changed(before: &str, after: &str) -> bool {
    let path = Path::new("settings.toml");
    let parse = |t: &str| settings::parse(path, t, Level::Project).ok();
    let globals = |s: Option<settings::Settings>| {
        let all = s.into_iter().flat_map(|s| s.values.into_iter());
        all.filter(|(k, _)| k.starts_with("globals.")).map(|(k, e)| (k, e.value)).collect::<BTreeMap<_, _>>()
    };
    globals(parse(before)) != globals(parse(after))
}

/// The replay's hold on the extensions' approvals (formula 1g point 2): in the stream `project`, each skill's
/// incorporation is a proposal for that skill, from the digest last pinned for it (any, for the first: the folder may
/// have stood before, F1G-16), whose files give its result (F1G-1); each adoption that names a proposal is one for a
/// declaration, from the policy it replaces, giving exactly that policy with its one table changed (F1G-2), naming the
/// widenings it makes and sealing the proposal's stream at least at the proposal (F1G-3).
pub fn validate(record: &Replay, proposals: &BTreeMap<String, Proposal>) -> Vec<Error> {
    let bad = |e: &Event, why: &str| refuse(Code::RecordTransitionInvalid, Some(&e.path), why.to_owned());
    let (mut pins, mut policy, mut errors) = (BTreeMap::<String, String>::new(), None::<String>, Vec::new());
    let (mut content, mut seal) = (String::new(), serde_json::Map::new());
    // The declaration's text applied to the policy before, its widenings, and the seal of its proposal's stream.
    let adopted = |p: &Value, q: &Proposal, before: &str, seal: &serde_json::Map<String, Value>| {
        let path = Path::new("settings.toml");
        let Ok(old) = settings::parse(path, before, Level::Project) else { return false };
        let u = &q.payload["units"][0];
        let table = table(u);
        let new = declare(before, &old, &table, u["text"].as_str());
        let Ok(parsed) = settings::parse(path, &new, Level::Project) else { return false };
        let widened: Vec<String> = settings::changes(&old, &parsed)
            .into_iter()
            .filter(|c| c.effect == settings::Effect::Widening)
            .map(|c| c.key)
            .collect();
        let under = |k: &str| k == table || k.starts_with(&format!("{table}."));
        let other = settings::changes(&old, &parsed).into_iter().any(|c| !under(&c.key));
        // No head behind what the adoption before sealed (F1G-19).
        let behind = seal.iter().any(|(s, h)| p["heads"][s]["seq"].as_u64() < h["seq"].as_u64());
        let stream = format!("fermento-{}", q.alias);
        let at = record.streams.get(&stream).into_iter().flatten().find(|e| e.value["payload"]["id"] == q.id.as_str());
        let sealed = at.is_some_and(|a| p["heads"][&stream]["seq"].as_u64().is_some_and(|s| s >= a.seq));
        sha256_hex(new.as_bytes()) == p["digest"].as_str().unwrap_or_default()
            && p["widened"] == json!(widened)
            && sealed
            && !other
            && !behind
    };
    for e in record.streams.get("project").into_iter().flatten() {
        let p = &e.value["payload"];
        let q = p
            .get(if e.kind == "policy-adopted" { "proposal" } else { "id" })
            .and_then(|id| proposals.get(id.as_str()?));
        let unit = q.map(|q| (&q.payload, &q.payload["units"][0]));
        match (e.kind.as_str(), unit) {
            ("policy-adopted", None)
                if p.get("proposal").is_none()
                    && !globals_changed(&content, p["content"].as_str().unwrap_or_default()) => {}
            ("policy-adopted", Some((qp, u)))
                if u["kind"] == "declaration"
                    && qp["base"].as_str() == policy.as_deref()
                    && qp["result"] == p["digest"]
                    && q.is_some_and(|q| adopted(p, q, &content, &seal)) => {}
            ("proposal-incorporated", Some((q, u))) => {
                let kind = u["kind"].as_str().unwrap_or_default();
                let name = format!("{}/{}", folder(kind), u["name"].as_str().unwrap_or_default());
                let file = |f: &Value| {
                    (f["path"].as_str().unwrap_or_default().to_owned(), f["text"].as_str().unwrap_or_default().into())
                };
                let files: Files = u["files"].as_array().into_iter().flatten().map(file).collect();
                let right = kind != "declaration"
                    && p["name"] == name.as_str()
                    && pins.get(&name).is_none_or(|from| q["base"] == from.as_str())
                    && q["result"] == p["result"]
                    && digest(&files) == p["result"].as_str().unwrap_or_default();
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
            content = p["content"].as_str().unwrap_or_default().to_owned();
            // Every head any adoption sealed, at its highest (F1G-19).
            for (k, h) in p["heads"].as_object().into_iter().flatten() {
                if seal.get(k).is_none_or(|o| o["seq"].as_u64() < h["seq"].as_u64()) {
                    seal.insert(k.clone(), h.clone());
                }
            }
        }
    }
    errors
}
