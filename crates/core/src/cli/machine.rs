//! `fabrewk machine <file> --say <words>` (formula 1h point 3; alambique 6.51): this machine's data, which the
//! integrator proposes and the maestro confirms in the chat, written by Fabrewk in the private folder. The file is
//! read as the machine's file is: only its keys, each with its own form, none retired. Without words it shows what it
//! would write and writes nothing; with them, the maestro's move, carried as formula 1d carries one, signs the file's
//! digest with their key, and Fabrewk writes the file with its confirmation. No record event is written: the
//! machine's data never travels with a project.

use super::{Cx, Failed, Options, Out, write};
use crate::code::{Code, refuse};
use crate::record::{Sign, encode, now_utc, sha256_hex};
use crate::settings::{self, Level, Val};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;

fn shown(v: &Val) -> String {
    let q = |s: &String| serde_json::to_string(s).unwrap_or_default();
    match v {
        Val::Bool(b) => b.to_string(),
        Val::Int(n) => n.to_string(),
        Val::Str(s) => q(s),
        Val::List(l) => format!("[{}]", l.iter().map(q).collect::<Vec<_>>().join(", ")),
    }
}

/// What writing `file` changes in the machine's file: each key added, changed or removed, and each retired key it
/// drops; with the file's text and digest, and the digest of the one it replaces.
struct Change {
    text: Vec<u8>,
    digest: String,
    replaces: Option<String>,
    lines: Vec<(&'static str, String, String)>,
}

/// Whether the folder's machine file is a regular file, never followed.
fn regular(folder: &Path) -> bool {
    std::fs::symlink_metadata(folder.join("machine.toml")).is_ok_and(|m| m.is_file())
}

fn change(cx: &Cx, file: &str) -> Result<Change, Failed> {
    let path = Path::new(file);
    let (text, new) = settings::read_text(path, Level::Machine).map_err(Failed::Refused)?;
    if let Some(key) = new.retired.keys().next() {
        let why = format!(
            "{key} no longer holds: each of its values becomes a key of its own, a detected value, or a line of a method"
        );
        return Err(refuse(Code::SettingsInvalid, Some(path), why).into());
    }
    let folder = cx.folder()?;
    // A regular file that no longer reads, a later binary's form among why, is replaced whole, which the preview says;
    // nothing of it is shown (F1H-33, F1H-39). What the folder's checks refuse stays refused, as does what is no
    // regular file.
    let read = crate::machine::machine_file(&folder);
    let unread =
        matches!(&read, Err(e) if e.iter().all(|e| e.code() == Some(Code::SettingsInvalid)) && regular(&folder));
    let old = if unread { None } else { read.map_err(Failed::Refused)? };
    let replaces = std::fs::read(folder.join("machine.toml")).ok().map(|b| sha256_hex(&b));
    let values = |s: Option<&settings::Settings>| -> BTreeMap<String, Val> {
        s.map(|s| s.values.iter().map(|(k, e)| (k.clone(), e.value.clone())).collect()).unwrap_or_default()
    };
    let (before, after) = (values(old.as_ref()), values(Some(&new)));
    let mut lines = Vec::new();
    if unread {
        lines.push(("unread", "machine.toml".to_owned(), String::new()));
    }
    for (k, v) in &after {
        match before.get(k) {
            None => lines.push(("added", k.clone(), shown(v))),
            Some(o) if o != v => lines.push(("changed", k.clone(), format!("{} → {}", shown(o), shown(v)))),
            Some(_) => {}
        }
    }
    for (k, v) in before.iter().filter(|(k, _)| !after.contains_key(*k)) {
        lines.push(("removed", k.clone(), shown(v)));
    }
    // A retired list's values are not shown: a note may hold anything, a credential too (F1H-5).
    for (k, v) in old.iter().flat_map(|o| &o.retired) {
        let v = match v {
            Val::List(l) => format!("[{}]", vec!["…"; l.len()].join(", ")),
            _ => "…".to_owned(),
        };
        lines.push(("retired", k.clone(), v));
    }
    let text = text.into_bytes();
    Ok(Change { digest: sha256_hex(&text), text, replaces, lines })
}

/// What `machine <file>` shows before the maestro's words: what it would write, and its digest.
pub(super) fn preview(cx: &Cx, file: &str) -> Option<(String, String)> {
    let c = change(cx, file).ok()?;
    Some((render(cx, &c), c.digest))
}

fn render(cx: &Cx, c: &Change) -> String {
    let mut text = format!("{}\n", cx.t("machine.heading", &[("digest", &c.digest[..12])]));
    if c.lines.is_empty() {
        text += &format!("  {}\n", cx.t("machine.same", &[]));
    }
    for (how, key, value) in &c.lines {
        // A retired key has no words of its own any more (formula 1h point 3).
        let about = match *how {
            "retired" | "unread" => cx.t(&format!("machine.{how}-about"), &[]),
            _ => super::config::about(cx, key),
        };
        text += &format!("  {}\n      {about}\n", cx.t(&format!("machine.{how}"), &[("key", key), ("value", value)]));
    }
    text
}

pub(super) fn run(cx: &Cx, file: &str, options: &Options) -> Result<Out, Failed> {
    let policy =
        cx.policy.as_ref().ok_or_else(|| refuse(Code::PolicyAbsent, Some(&cx.domain), "no policy is adopted"))?;
    let c = change(cx, file)?;
    // What the terminal showed before the words is what is signed (F1B-10; F1H-4).
    if options.seen.as_ref().is_some_and(|seen| *seen != c.digest) {
        return Err(refuse(Code::MachineChanged, Some(Path::new(file)), "it changed after it was shown").into());
    }
    let lines: Vec<Value> =
        c.lines.iter().map(|(how, key, value)| json!({"change": how, "key": key, "value": value})).collect();
    let mut doc = json!({"schema": "fabrewk.machine/1", "digest": c.digest, "replaces": c.replaces, "changes": lines, "written": false});
    let mut text = render(cx, &c);
    if options.say.is_none() {
        text += &format!("{}\n", cx.t("machine.unwritten", &[]));
        return Ok(Out::new(doc, text));
    }
    let (alias, actor, signer) = write::maestro(cx, policy)?;
    let say = write::words(cx, policy, &alias, options)?;
    let payload = json!({
        "kind": "machine-confirmed", "digest": c.digest, "replaces": c.replaces, "actor": actor,
        "say": {"text": say.text, "lang": say.lang}, "at": now_utc(), "policy": policy.digest,
    });
    let bytes = encode(&payload).ok_or_else(|| refuse(Code::ToolFailed, None, "the confirmation does not encode"))?;
    let signature = signer.sign(&bytes)?;
    crate::machine::write_confirmed(&cx.folder()?, &c.text, &bytes, &signature)?;
    doc["written"] = json!(true);
    text += &format!("{}\n", cx.t("machine.written", &[("alias", &alias)]));
    Ok(Out::new(doc, text))
}
