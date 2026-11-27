//! The project's global extensions (formula 1g points 1 and 2; alambique section 2, 6.38): the skills of
//! `.brewstillery/skills/`, each pinned to the digest of the files a maestro approved, and the declarations of the
//! project file's `globals` tables; the edit that proposes one, what approving it writes, and the replay's and
//! `check`'s hold on both. A declaration's approval is an adoption of the project file that names its proposal.

use crate::alambique::Doc;
use crate::code::{Code, Error, io_at, refuse};
use crate::fermento::Proposal;
use crate::record::{Event, Replay, Repo, committed, sha256_hex, staged, subject_digest};
use crate::settings::{self, Level, Policy};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The folder of the skills, in the domain.
pub const SKILLS: &str = "skills";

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
    let root = domain.join(SKILLS).join(name);
    let mut out = Files::new();
    match std::fs::symlink_metadata(&root) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(out),
        Err(e) => return Err(io_at(&root)(e)),
        Ok(m) if !m.is_dir() || !crate::code::unlinked(domain, &format!("{SKILLS}/{name}")) => {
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
    let files = on_disk(domain, name)?;
    let at = domain.join(SKILLS).join(name);
    if digest(&files) != before {
        return Err(refuse(
            Code::ProposalStale,
            Some(&at),
            "the skill's folder is not the version the approval starts from",
        ));
    }
    for (path, bytes) in files.iter().filter(|_| repo.is_some()) {
        let rel = PathBuf::from(SKILLS).join(name).join(path);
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
    let root = domain.join(SKILLS).join(name);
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

/// The digest each skill was last approved at, by name; one an approval removed is not listed.
pub fn pins(record: &Replay) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let incorporated =
        record.streams.get("project").into_iter().flatten().filter(|e| e.kind == "proposal-incorporated");
    for p in incorporated.map(|e| &e.value["payload"]) {
        let (name, result) = (p["name"].as_str().unwrap_or_default(), p["result"].as_str().unwrap_or_default());
        match result == digest(&Files::new()) {
            true => _ = out.remove(name),
            false => _ = out.insert(name.to_owned(), result.to_owned()),
        }
    }
    out
}

/// C7 for the skills (formula 1g point 1): each folder of `skills/` is one a maestro approved, as approved, and each
/// approved one is there; every other case is `SKILL_CHANGED`.
pub fn check(record: &Replay, domain: &Path) -> Vec<Error> {
    let (dir, pins) = (domain.join(SKILLS), pins(record));
    let mut names: Vec<String> = pins.keys().cloned().collect();
    for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
        names.extend(entry.file_name().into_string().ok().filter(|n| !pins.contains_key(n)));
    }
    let mut out = Vec::new();
    for name in names {
        let at = dir.join(&name);
        let why = match (pins.get(&name), on_disk(domain, &name)) {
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
    if u["kind"] == "skill" {
        let current = on_disk(domain, &name).map_err(|e| vec![e])?;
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
                let name = u["name"].as_str().unwrap_or_default();
                let from = pins.get(name).unwrap_or(&empty);
                let right = u["kind"] == "skill"
                    && p["name"] == name
                    && q["base"] == from.as_str()
                    && q["result"] == p["result"];
                if !right {
                    errors
                        .push(bad(e, "a skill's approval starts from the version last approved and gives its result"));
                }
                pins.insert(name.to_owned(), p["result"].as_str().unwrap_or_default().to_owned());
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
