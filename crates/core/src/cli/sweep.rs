//! `fabrewk sweep <alias> --answer <file>` and `fabrewk discard <proposal> --say <words>` (REQ-FER-3, REQ-FER-4,
//! REQ-FER-9; section 5; part 8a, D-072; formula 1e). A sweep takes the integrator's answer to one maintainer's
//! fermento as it stands, committed or not: it records what it answered, one proposal for each drafted edit and a
//! withdrawal for each proposal the answer withdraws, and rewrites only the text below the Agent heading, from the
//! record. A discard is a maestro's signed move on a pending proposal; it rewrites nothing: the answer shows it at the
//! next sweep. A proposal asked in the chat is recorded by `propose` with no fermento (formula 1f point 5).

use super::adopt::written_lines;
use super::write::{self, Plan, View};
use super::{Cx, Failed, Options, Out};
use crate::code::{Code, Error, refuse};
use crate::fermento::{self, Proposal};
use crate::record::{Draft, Event, Replay, StreamKind, sha256_hex, stream_kind, subject_digest};
use crate::{identity, settings, table};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// What a sweep reports: the ideas it answered, and the proposals it recorded and withdrew.
struct Swept {
    ideas: usize,
    recorded: Vec<String>,
    withdrawn: Vec<String>,
}

/// Every stage and task stream's head, as a sweep saw them (REQ-TASK-6).
fn heads(record: &Replay) -> Value {
    let streams =
        record.streams.iter().filter(|(s, _)| matches!(stream_kind(s), Some(StreamKind::Stage | StreamKind::Task)));
    let map: BTreeMap<&String, Value> = streams
        .filter_map(|(s, events)| Some((s, events.last().map(|e| json!({"seq": e.seq, "digest": e.digest}))?)))
        .collect();
    json!(map)
}

fn plan(cx: &Cx, alias: &str, answer: &Value, path: &Path, record: &Replay) -> Result<Plan<Swept>, Failed> {
    let st = write::state(cx, record)?;
    if !identity::maintainers(&st.policy.settings).iter().any(|m| m.alias == alias) {
        return Err(
            refuse(Code::MaintainerUnlisted, None, format!("{alias} is no maintainer of the policy in force")).into()
        );
    }
    let lang = super::catalogue(&write::interaction_lang(cx, &st.policy, alias)?);
    let (text, parts) = fermento::open(&cx.domain, alias, lang)?;
    let digest = fermento::input_digest(&text, &parts);
    // Each idea is a passage of the input as it stands, found there once (formula 1e point 3); the record keeps its
    // digest, never the maintainer's text.
    let input = parts.input(&text);
    let given = answer["ideas"].as_array().map(Vec::as_slice).unwrap_or_default();
    for (i, g) in given.iter().enumerate() {
        let idea = g["idea"].as_str().unwrap_or_default();
        // Once, counting the occurrences that overlap (F1E-3): the first, and none starting after its first character.
        let first = input.find(idea).filter(|_| !idea.trim().is_empty());
        let again = first.zip(idea.chars().next()).is_some_and(|(i, c)| input[i + c.len_utf8()..].contains(idea));
        if first.is_none() || again {
            let why = format!("idea {} of the answer does not stand once in the fermento's input", i + 1);
            return Err(refuse(Code::PointChanged, Some(path), why).into());
        }
    }
    let agent = &answer["agent"];
    let actor = json!({
        "kind": "agent", "tool": agent["tool"], "provider": agent["provider"], "modelRequested": agent["model"],
        "modelObserved": null,
    });
    let draft = |kind: &str, actor: &Value, payload: Value| Draft {
        kind: kind.into(),
        actor: actor.clone(),
        policy: st.policy.digest.clone(),
        instance: String::new(),
        say: None,
        payload,
    };
    let idea = |g: &Value| sha256_hex(g["idea"].as_str().unwrap_or_default().as_bytes());
    let swept: Vec<Value> =
        given.iter().map(|g| json!({"idea": idea(g), "recommendation": g["recommendation"]})).collect();
    let stream = format!("fermento-{alias}");
    let mut events = vec![(
        stream.clone(),
        draft("sweep-recorded", &actor, fermento::sweep_payload(&digest, &json!(swept), heads(record))),
    )];
    let known = fermento::proposals(record)?;
    let fabrewk = json!({"kind": "fabrewk"});
    let mut out = Swept { ideas: given.len(), recorded: Vec::new(), withdrawn: Vec::new() };
    // A proposal stands until a maestro decides it or the answer withdraws it, whether its idea still stands in the
    // fermento or not (formula 1e point 4).
    for id in answer["withdraw"].as_array().into_iter().flatten().filter_map(Value::as_str) {
        let p = known.get(id).filter(|p| p.alias == alias);
        let p =
            p.ok_or_else(|| refuse(Code::ProposalUnknown, Some(path), format!("{id} is no proposal of {alias}")))?;
        table::step("proposal", Some(p.state), "proposal-withdrawn")?;
        out.withdrawn.push(p.id.clone());
        events.push((stream.clone(), draft("proposal-withdrawn", &fabrewk, json!({"id": p.id, "why": "answer"}))));
    }
    for g in given {
        let Some(edit) = g.get("edit") else { continue };
        let (id, payload) = recorded(alias, "idea", json!(idea(g)), edit)?;
        // The same edit swept again is the proposal already on record; an identifier two different edits share is not,
        // whether on record or in this answer (F1F-14).
        if out.recorded.contains(&id) {
            return Err(refuse(Code::RecordIdCollision, Some(path), format!("{id} names two proposals")).into());
        }
        match known.get(&id) {
            Some(Proposal { alias: from, payload: old, .. }) if from == alias && *old == payload => continue,
            Some(_) => {
                return Err(refuse(Code::RecordIdCollision, Some(path), format!("{id} names another proposal")).into());
            }
            None => {}
        }
        out.recorded.push(id);
        events.push((stream.clone(), draft("proposal-recorded", &actor, payload)));
    }
    // The fermento as this sweep will write it, from the record with its events, split before anything is written:
    // what it shows, old proposals included, must leave the parts as they are (F1C-4).
    let mut prospect = Replay::default();
    for (s, held) in record
        .streams
        .iter()
        .filter(|(s, _)| s.starts_with("fermento-") || matches!(s.as_str(), "alambique" | "rules" | "formula"))
    {
        prospect.streams.insert(s.clone(), held.clone());
    }
    for (s, d) in &events {
        let value = json!({"kind": d.kind, "actor": d.actor, "payload": d.payload});
        let e = Event {
            stream: s.clone(),
            seq: 0,
            digest: String::new(),
            kind: d.kind.clone(),
            value,
            path: PathBuf::new(),
        };
        prospect.streams.entry(s.clone()).or_default().push(e);
    }
    if fermento::composed(&text, &parts, alias, lang, &fermento::answer(&prospect, alias, lang)).is_none() {
        let why = "the answer, with what the fermento already shows, would not leave its parts as they are";
        return Err(refuse(Code::AnswerInvalid, Some(path), why).into());
    }
    let name = alias.to_owned();
    let answer = Box::new(move |r: &Replay| fermento::answer(r, &name, lang));
    let view = View { alias: alias.to_owned(), digest, lang, answer };
    Ok(Plan { events, signer: None, sealed: false, view: Some(view), alambique: None, then: None, out })
}

/// A proposal's payload and identifier: `edit` tied by `tie` to what asked for it, an idea's digest or the words asked
/// in the chat. Two maintainers' identical edits are two proposals: the identifier also names the fermento's stream.
fn recorded(alias: &str, tie: &str, by: Value, edit: &Value) -> Result<(String, Value), Error> {
    let mut payload = json!({tie: by});
    for field in ["target", "base", "units", "keys", "result"] {
        payload[field] = edit[field].clone();
    }
    let id =
        format!("p-{}", &subject_digest(&json!({"fermento": alias, "proposal": payload})).unwrap_or_default()[..8]);
    payload["id"] = json!(id);
    fermento::check("proposal-recorded", &payload)?;
    Ok((id, payload))
}

/// `fabrewk propose <file>` with an edit a maestro asked for in the chat (6.8; formula 1f point 5): recorded as a
/// sweep records one, in that maintainer's stream, tied to their words, which the record keeps; no fermento is read or
/// written. A maestro approves or discards it with the same signed move.
pub(super) fn asked(cx: &Cx, path: &Path, file: &Value) -> Result<Out, Failed> {
    fermento::check_chat(file).map_err(|e| refuse(Code::AnswerInvalid, Some(path), e.detail()))?;
    let (asked, agent) = (&file["asked"], &file["agent"]);
    let alias = asked["alias"].as_str().unwrap_or_default();
    let plan = |record: &Replay| -> Result<Plan<String>, Failed> {
        let st = write::state(cx, record)?;
        // Asked by a maestro, as the chat's moves are (6.8; F1F-5): a contributor's idea goes through their fermento.
        match identity::maintainers(&st.policy.settings).into_iter().find(|m| m.alias == alias) {
            None => {
                let why = format!("{alias} is no maintainer of the policy in force");
                return Err(refuse(Code::MaintainerUnlisted, Some(path), why).into());
            }
            Some(m) if m.role != "maestro" => {
                return Err(refuse(Code::RoleForbidden, Some(path), format!("{alias} is no maestro")).into());
            }
            Some(_) => {}
        }
        let words = json!({"text": asked["text"], "lang": asked["lang"]});
        let (id, payload) = recorded(alias, "asked", words, &file["edit"])?;
        if fermento::proposals(record)?.contains_key(&id) {
            return Err(refuse(Code::RecordIdCollision, Some(path), format!("{id} is a proposal already")).into());
        }
        let actor = json!({
            "kind": "agent", "tool": agent["tool"], "provider": agent["provider"], "modelRequested": agent["model"],
            "modelObserved": null,
        });
        let draft = Draft {
            kind: "proposal-recorded".into(),
            actor,
            policy: st.policy.digest.clone(),
            instance: String::new(),
            say: None,
            payload,
        };
        let events = vec![(format!("fermento-{alias}"), draft)];
        Ok(Plan { events, signer: None, sealed: false, view: None, alambique: None, then: None, out: id })
    };
    let (id, written) = write::run(cx, plan)?;
    let target = file["edit"]["target"].as_str().unwrap_or_default();
    let what = cx.t(&format!("fermento.target.{target}"), &[]);
    let mut text = cx.t("propose.asked", &[("id", &id), ("alias", alias), ("target", &what)]) + "\n";
    let mut doc = json!({"schema": "fabrewk.asked/1", "id": id, "alias": alias, "target": target});
    text += &written_lines(cx, &written, &mut doc);
    text += &cx.next(&[&format!("fabrewk approve {id}"), &format!("fabrewk discard {id}")]);
    Ok(Out::new(doc, text))
}

/// `fabrewk sweep <alias> --answer <file>`.
pub(super) fn sweep(cx: &Cx, alias: &str, options: &Options) -> Result<Out, Failed> {
    if !settings::is_alias(alias) {
        return Err(refuse(Code::AliasInvalid, None, format!("{alias:?} is not an alias")).into());
    }
    let path = cx.root.join(options.answer.as_deref().unwrap_or_default());
    let answer = super::propose::read(&path, Code::AnswerInvalid)?;
    fermento::check_answer(&answer).map_err(|e| match e {
        Error::Refused { code, detail, .. } => refuse(code, Some(&path), detail),
        other => other,
    })?;
    let (swept, written) = write::run(cx, |record| plan(cx, alias, &answer, &path, record))?;
    let count = |n: usize| n.to_string();
    let params = [
        ("alias", alias),
        ("ideas", &count(swept.ideas)),
        ("recorded", &count(swept.recorded.len())),
        ("withdrawn", &count(swept.withdrawn.len())),
    ];
    let mut text = cx.t("sweep.done", &params) + "\n";
    let mut doc = json!({
        "schema": "fabrewk.swept/3", "alias": alias, "ideas": swept.ideas, "proposals": swept.recorded,
        "withdrawn": swept.withdrawn,
    });
    text += &written_lines(cx, &written, &mut doc);
    text += &cx.next(&["fabrewk status"]);
    Ok(Out::new(doc, text))
}

/// `fabrewk discard <proposal> --say <words>`.
pub(super) fn discard(cx: &Cx, id: &str, options: &Options) -> Result<Out, Failed> {
    write::no_extension(cx)?;
    let plan = |record: &Replay| -> Result<Plan<String>, Failed> {
        let policy = write::state(cx, record)?.policy;
        let all = fermento::proposals(record)?;
        let p = all
            .get(id)
            .ok_or_else(|| refuse(Code::ProposalUnknown, None, format!("{id} is no proposal of the record")))?;
        table::step("proposal", Some(p.state), "proposal-discarded")?;
        let (alias, actor, signer) = write::person(cx, &policy, "proposal-discarded")?;
        let say = Some(write::words(cx, &policy, &alias, options)?);
        let draft = Draft {
            kind: "proposal-discarded".into(),
            actor,
            policy: policy.digest.clone(),
            instance: String::new(),
            say,
            payload: json!({"id": p.id}),
        };
        let events = vec![(format!("fermento-{}", p.alias), draft)];
        Ok(Plan {
            events,
            signer: Some(signer),
            sealed: false,
            view: None,
            alambique: None,
            then: None,
            out: p.id.clone(),
        })
    };
    let (id, written) = write::run(cx, plan)?;
    let mut text = cx.t("discard.done", &[("id", &id)]) + "\n";
    let mut doc = json!({"schema": "fabrewk.discarded/2", "id": id});
    text += &written_lines(cx, &written, &mut doc);
    text += &cx.next(&["fabrewk status"]);
    Ok(Out::new(doc, text))
}
