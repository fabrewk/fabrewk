//! Schema 1's envelope (REQ-REG-1, REQ-REG-2, REQ-REG-9): the closed list of section 3's kinds, the streams, the
//! actor of each kind, and the check of one event's fields against its place. Payloads beyond the creating nonce are
//! fixed by the part that first builds each kind (D-047).

use super::canon::{encode, hex, sha256_hex};
use super::{Code, time};
use serde_json::{Value, json};
use std::io::Read;

/// The kind of a stream, from its name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamKind {
    Project,
    Alambique,
    Rules,
    Formula,
    Fermento,
    Stage,
    Task,
    Ext,
    Bootstrap,
}

/// Who may record a kind: a person (signed, with words), Fabrewk, an agent, any actor but a person (an agent, Fabrewk
/// or an extension, REQ-EXT-3), an extension, or a person or, inside the approved formula, an agent, unsigned, with no
/// words, citing the formula (formula 1b point 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    Person,
    Fabrewk,
    Agent,
    NotPerson,
    Extension,
    Delegated,
}

use Class::{Agent, Delegated, Extension, Fabrewk, NotPerson, Person};
use StreamKind::{Alambique, Bootstrap, Ext, Fermento, Formula, Project, Rules, Stage, Task};

/// Every kind of schema 1, the stream it is recorded in, and its actor (core-specification section 3).
pub const KINDS: &[(&str, StreamKind, Class)] = &[
    ("assessed", Project, Person),
    ("publication-decided", Project, Person),
    ("policy-adopted", Project, Person),
    // A skill's approval (formula 1g point 2); a declaration's is the adoption that names its proposal.
    ("proposal-incorporated", Project, Person),
    ("installed", Project, Fabrewk),
    ("alambique-baseline", Alambique, Person),
    ("proposal-incorporated", Alambique, Person),
    ("proposal-incorporated", Rules, Person),
    ("direct-edit-approved", Alambique, Person),
    // The formula (FORMULA.md, formula 1a): its approvals, its first imported from a signed commit, its cuts, and the
    // maestro's audit of each one reported (formula 1d point 4).
    ("formula-imported", Formula, Fabrewk),
    ("formula-approved", Formula, Person),
    ("proposal-incorporated", Formula, Person),
    ("cut-recorded", Formula, Fabrewk),
    ("cut-audited", Formula, Person),
    ("sweep-recorded", Fermento, Agent),
    ("proposal-recorded", Fermento, Agent),
    ("proposal-withdrawn", Fermento, Fabrewk),
    ("proposal-discarded", Fermento, Person),
    ("stage-proposed", Stage, NotPerson),
    ("stage-authorized", Stage, Delegated),
    ("stage-closed", Stage, Delegated),
    ("task-proposed", Task, NotPerson),
    ("task-authorized", Task, Delegated),
    ("run-started", Task, Delegated),
    ("attempt-started", Task, Fabrewk),
    ("attempt-ended", Task, Fabrewk),
    ("candidate-recorded", Task, Fabrewk),
    ("check-recorded", Task, Fabrewk),
    ("review-recorded", Task, Fabrewk),
    ("task-verified", Task, Fabrewk),
    ("task-halted", Task, Fabrewk),
    ("task-accepted", Task, Delegated),
    ("merge-failed", Task, Fabrewk),
    ("task-integrated", Task, Fabrewk),
    ("task-rejected", Task, Delegated),
    ("extension-note", Ext, Extension),
    ("entry-imported", Bootstrap, Fabrewk),
    ("bootstrap-imported", Bootstrap, Fabrewk),
];

/// The fields of every event of schema 1; a person's event has `say` besides.
pub const FIELDS: [&str; 11] =
    ["actor", "at", "fabrewk", "instance", "kind", "payload", "policy", "prev", "schema", "seq", "stream"];

/// The actor class of a kind of schema 1.
pub fn class_of(kind: &str) -> Option<Class> {
    KINDS.iter().find(|k| k.0 == kind).map(|k| k.2)
}

/// The kind of the stream named `name`, if the name is valid (REQ-REG-1).
pub fn stream_kind(name: &str) -> Option<StreamKind> {
    let kind = match name {
        "project" => Project,
        "alambique" => Alambique,
        "rules" => Rules,
        "formula" => Formula,
        "bootstrap" => Bootstrap,
        _ if name.strip_prefix("fermento-").is_some_and(is_name) => Fermento,
        _ if name.strip_prefix("stage-").is_some_and(|id| is_id(id, 's')) => Stage,
        _ if name.strip_prefix("task-").is_some_and(|id| is_id(id, 't')) => Task,
        _ if name.strip_prefix("ext-").is_some_and(is_name) => Ext,
        _ => return None,
    };
    Some(kind)
}

/// The stream a creating event opens: `stage-s-…` or `task-t-…`, from the digest of its canonical payload.
pub fn subject_stream(kind: &str, payload: &Value) -> Option<String> {
    let (prefix, letter) = match kind {
        "stage-proposed" => ("stage", 's'),
        "task-proposed" => ("task", 't'),
        _ => return None,
    };
    Some(format!("{prefix}-{letter}-{}", &subject_digest(payload)?[..8]))
}

/// A stage's or a task's digest (REQ-TASK-2): the SHA-256 of its creating payload, canonical, without the final
/// newline; its identifier is the first 8 digits.
pub fn subject_digest(payload: &Value) -> Option<String> {
    let mut bytes = encode(payload)?;
    bytes.pop();
    Some(sha256_hex(&bytes))
}

/// Whether a kind creates its subject, so it opens its stream (`stage-proposed`, `task-proposed`).
pub(crate) fn is_creation(kind: &str) -> bool {
    matches!(kind, "stage-proposed" | "task-proposed")
}

/// A random nonce of 16 bytes, as 32 hexadecimal digits, for a creating payload (REQ-REG-1).
pub fn nonce() -> std::io::Result<String> {
    // The crash suite's seam: a nonce chosen by a test, to provoke an identifier's collision (P7D3A-15).
    #[cfg(feature = "fault-injection")]
    if let Ok(n) = std::env::var("FABREWK_FAULT_NONCE") {
        return Ok(n);
    }
    let mut bytes = [0u8; 16];
    std::fs::File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(hex(&bytes))
}

/// A person's words and their language tag.
#[derive(Debug, Clone)]
pub struct Say {
    pub text: String,
    pub lang: String,
}

/// What the caller decides of a new event; the record fills `schema`, `stream`, `seq`, `prev`, `at` and `fabrewk`.
#[derive(Debug, Clone)]
pub struct Draft {
    pub kind: String,
    pub actor: Value,
    pub policy: String,
    pub instance: String,
    pub say: Option<Say>,
    pub payload: Value,
}

impl Draft {
    /// The event this draft makes at `seq` of `stream` after `prev`; [`super::Session::append`] writes it.
    pub fn build(&self, stream: &str, seq: u64, prev: Option<&str>) -> Value {
        let mut v = json!({
            "schema": 1, "stream": stream, "seq": seq, "prev": prev, "kind": self.kind, "at": time::now_utc(),
            "instance": self.instance, "fabrewk": crate::VERSION, "actor": self.actor, "policy": self.policy,
            "payload": self.payload,
        });
        if let Some(say) = &self.say {
            v["say"] = json!({"text": say.text, "lang": say.lang});
        }
        v
    }
}

/// Checks an event's fields against schema 1 and its place (`stream`, `seq` from the file's name); gives its class.
pub(crate) fn check(v: &Value, stream: &str, seq: u64) -> Result<Class, (Code, &'static str)> {
    use Code::{RecordBroken as Broken, RecordTransitionInvalid as Invalid, RecordVersionUnknown as Unknown};
    let o = v.as_object().ok_or((Unknown, "not an object"))?;
    if o.get("schema") != Some(&json!(1)) {
        return Err((Unknown, "schema"));
    }
    let kind = o.get("kind").and_then(Value::as_str).ok_or((Unknown, "kind"))?;
    let class = class_of(kind).ok_or((Unknown, "kind"))?;
    let say = o.contains_key("say");
    if o.len() != FIELDS.len() + usize::from(say) || !FIELDS.iter().all(|f| o.contains_key(*f)) {
        return Err((Unknown, "fields"));
    }
    let (Some(at_stream), Some(at_seq)) = (o["stream"].as_str(), o["seq"].as_u64()) else {
        return Err((Unknown, "stream or seq"));
    };
    let prev_ok = o["prev"].is_null() || o["prev"].as_str().is_some_and(|p| is_hex(p, 64));
    let text = |f: &str| o[f].as_str().is_some_and(|s| !s.is_empty());
    let types_ok = prev_ok
        && o["at"].as_str().is_some_and(time::is_utc_timestamp)
        && text("instance")
        && text("fabrewk")
        && o["policy"].as_str().is_some_and(|p| is_hex(p, 64))
        && o["payload"].is_object();
    let actor = actor_class(&o["actor"]);
    if !types_ok || actor.is_none() {
        return Err((Unknown, "field types"));
    }
    if at_stream != stream || at_seq != seq {
        return Err((Broken, "stream or seq differs from the file's place"));
    }
    if o["prev"].is_null() != (seq == 1) {
        return Err((Broken, "prev"));
    }
    let place = stream_kind(stream).ok_or((Broken, "stream name"))?;
    if !KINDS.iter().any(|k| k.0 == kind && k.1 == place) {
        return Err((Invalid, "kind not recorded in this stream"));
    }
    if actor != Some(class)
        && !(class == NotPerson && matches!(actor, Some(Agent | Fabrewk | Extension)))
        && !(class == Delegated && matches!(actor, Some(Person | Agent)))
    {
        return Err((Invalid, "actor"));
    }
    // A delegated move is its actor's: a person's, signed with words, or an agent's, which cites the formula.
    let class = actor.filter(|_| class == Delegated).unwrap_or(class);
    if say != (class == Person) {
        return Err((Invalid, "words on a move that is not a person's, or a person's move without words"));
    }
    if matches!(class_of(kind), Some(Delegated)) && o["payload"].get("formula").is_some() != (class == Agent) {
        return Err((Invalid, "an agent's move cites the formula, and a person's does not"));
    }
    // A widening is a person's extraordinary authorization (formula 1b point 5): an agent's move names none.
    if class == Agent && o["payload"]["widened"].as_array().is_some_and(|w| !w.is_empty()) {
        return Err((Invalid, "an agent's move names no widening"));
    }
    if say {
        let w = o["say"].as_object().filter(|w| w.len() == 2);
        let (Some(words), Some(lang)) =
            (w.and_then(|w| w.get("text")?.as_str()), w.and_then(|w| w.get("lang")?.as_str()))
        else {
            return Err((Unknown, "say"));
        };
        if lang.is_empty() {
            return Err((Unknown, "say"));
        }
        if words.trim().is_empty() {
            return Err((Invalid, "empty words"));
        }
    }
    let nonce = o["payload"].get("nonce").and_then(Value::as_str);
    if is_creation(kind) && !nonce.is_some_and(|n| is_hex(n, 32)) {
        return Err((Unknown, "nonce"));
    }
    if kind == "policy-adopted" {
        policy_payload(&o["payload"])?;
    }
    if kind == "publication-decided" {
        publication_payload(&o["payload"])?;
    }
    if kind == "assessed" || kind == "installed" || kind == "bootstrap-imported" {
        installation_payload(kind, &o["payload"])?;
    }
    if kind == "entry-imported" {
        entry_payload(&o["payload"])?;
    }
    if !crate::task::shape(kind, &o["payload"]) || !crate::fermento::shape(kind, &o["payload"]) {
        return Err((Unknown, "payload"));
    }
    Ok(class)
}

/// `publication-decided`'s payload (part 7c2b, D-051): exactly `mode` (`published`, `own-repository` or `unpublished`)
/// and `warningShown` (whether the publication warning was shown); the maintainers' words are the move's `say`.
fn publication_payload(p: &Value) -> Result<(), (Code, &'static str)> {
    let o = p.as_object().filter(|o| o.len() == 2);
    let mode = o.and_then(|o| o.get("mode")?.as_str());
    let shown = o.and_then(|o| o.get("warningShown")?.as_bool());
    if !mode.is_some_and(|m| ["published", "own-repository", "unpublished"].contains(&m)) || shown.is_none() {
        return Err((Code::RecordVersionUnknown, "payload"));
    }
    Ok(())
}

/// `entry-imported`'s payload (phase 11, D-113 point 5): exactly `key` and `title` (strings, or both `null` for the
/// opening), `fields` (`[label, value]` pairs of strings) and `text` (a string).
fn entry_payload(p: &Value) -> Result<(), (Code, &'static str)> {
    let o = p.as_object().filter(|o| o.len() == 4);
    let field = |f: &str| o.and_then(|o| o.get(f));
    let pair = |f: &Value| f.as_array().is_some_and(|a| a.len() == 2 && a.iter().all(Value::is_string));
    let named = matches!((field("key"), field("title")), (Some(Value::String(_)), Some(Value::String(_))))
        || (field("key").is_some_and(Value::is_null) && field("title").is_some_and(Value::is_null));
    let fields = field("fields").and_then(Value::as_array).is_some_and(|f| f.iter().all(pair));
    match named && fields && field("text").is_some_and(Value::is_string) {
        true => Ok(()),
        false => Err((Code::RecordVersionUnknown, "payload")),
    }
}

/// The installation's payloads (part 10b, D-097 point 6): `assessed`'s is exactly `plan` (the plan `assess` gave, an
/// object, which holds the verdict and its reasons) and `digest` (the SHA-256 of its canonical bytes, its identity);
/// `installed`'s, exactly `plan` (that digest) and `files` (the receipt: each file written or changed, `path` as the plan
/// names it and `digest` of its bytes after); `bootstrap-imported`'s, exactly `plan`, `entries` (an integer) and `files`
/// (D-113 point 5). A malformed payload is `RECORD_VERSION_UNKNOWN`; a digest that is not the plan's is `RECORD_BROKEN`.
fn installation_payload(kind: &str, p: &Value) -> Result<(), (Code, &'static str)> {
    let imported = kind == "bootstrap-imported";
    let o = p.as_object().filter(|o| o.len() == 2 + usize::from(imported));
    let o = o.filter(|o| !imported || o.get("entries").is_some_and(Value::is_u64));
    let digest = o.and_then(|o| o.get(if kind == "assessed" { "digest" } else { "plan" })?.as_str());
    let file = |f: &Value| {
        let f = f.as_object().filter(|f| f.len() == 2);
        f.and_then(|f| f.get("path")?.as_str()).is_some_and(|p| !p.is_empty())
            && f.and_then(|f| f.get("digest")?.as_str()).is_some_and(|d| is_hex(d, 64))
    };
    let body = match kind {
        "assessed" => o.and_then(|o| o.get("plan")).filter(|p| p.is_object()),
        _ => o.and_then(|o| o.get("files")).filter(|f| f.as_array().is_some_and(|a| a.iter().all(file))),
    };
    let (Some(digest), Some(body)) = (digest.filter(|d| is_hex(d, 64)), body) else {
        return Err((Code::RecordVersionUnknown, "payload"));
    };
    if kind == "assessed" && encode(body).is_none_or(|b| sha256_hex(&b) != digest) {
        return Err((Code::RecordBroken, "the plan's digest is not its content's"));
    }
    Ok(())
}

/// `policy-adopted`'s payload (parts 7c1 and 7c2a, D-050): exactly `content` (the project file's text), `digest` (its
/// SHA-256), `heads` (the seal: every other stream's head at the adoption, `{"digest","seq"}` by stream) and `widened`
/// (the widenings named, each a key path).
fn policy_payload(p: &Value) -> Result<(), (Code, &'static str)> {
    // An adoption that approves a declaration names its proposal besides (formula 1g point 2).
    let named = p.get("proposal").map(|id| id.as_str().is_some_and(|id| is_id(id, 'p')));
    let o = p.as_object().filter(|o| o.len() == 4 + usize::from(named.is_some()) && named != Some(false));
    let field = |f: &str| o.and_then(|o| o.get(f));
    let (Some(content), Some(digest), Some(heads), Some(widened)) = (
        field("content").and_then(Value::as_str),
        field("digest").and_then(Value::as_str),
        field("heads").and_then(Value::as_object),
        field("widened").and_then(Value::as_array),
    ) else {
        return Err((Code::RecordVersionUnknown, "payload"));
    };
    let head = |(stream, h): (&String, &Value)| {
        let h = h.as_object().filter(|h| h.len() == 2);
        stream != "project"
            && stream_kind(stream).is_some()
            && h.and_then(|h| h.get("digest")?.as_str()).is_some_and(|d| is_hex(d, 64))
            && h.and_then(|h| h.get("seq")?.as_u64()).is_some_and(|s| s > 0)
    };
    if !widened.iter().all(|w| w.as_str().is_some_and(|w| !w.is_empty())) || !heads.iter().all(head) {
        return Err((Code::RecordVersionUnknown, "payload"));
    }
    if sha256_hex(content.as_bytes()) != digest {
        return Err((Code::RecordBroken, "the policy's digest is not its content's"));
    }
    Ok(())
}

fn actor_class(a: &Value) -> Option<Class> {
    let o = a.as_object()?;
    let has = |keys: &[&str]| o.len() == keys.len() && keys.iter().all(|k| o.contains_key(*k));
    let text = |f: &str| o.get(f).and_then(Value::as_str).is_some_and(|s| !s.is_empty());
    let class = match o.get("kind")?.as_str()? {
        "person" => Person,
        "agent" => Agent,
        "extension" => Extension,
        "fabrewk" => Fabrewk,
        _ => return None,
    };
    let ok = match class {
        // A person's move an agent carried names it (formula 1d point 1): its tool and provider.
        Person => {
            (has(&["kind", "alias", "role"])
                || has(&["kind", "alias", "role", "carrier"])
                    && o["carrier"].as_object().is_some_and(|c| {
                        c.len() == 2
                            && ["tool", "provider"]
                                .iter()
                                .all(|f| c.get(*f).and_then(Value::as_str).is_some_and(|s| !s.is_empty()))
                    }))
                && o["alias"].as_str().is_some_and(is_name)
                && matches!(o["role"].as_str(), Some("maestro" | "supervisor" | "contributor"))
        }
        Agent => {
            has(&["kind", "tool", "provider", "modelRequested", "modelObserved"])
                && text("tool")
                && text("provider")
                // `null` for an agent Fabrewk did not dispatch, the integrator, whose model no one requested of it.
                && (o["modelRequested"].is_null() || text("modelRequested"))
                && (o["modelObserved"].is_null() || o["modelObserved"].is_string())
        }
        Extension => {
            has(&["kind", "name", "digest"])
                && o["name"].as_str().is_some_and(is_name)
                && o["digest"].as_str().is_some_and(|d| is_hex(d, 64))
        }
        Fabrewk | NotPerson | Delegated => has(&["kind"]),
    };
    ok.then_some(class)
}

/// The alias pattern of REQ-DOM-3, also used for extension names: `^[a-z][a-z0-9]*(-[a-z0-9]+)*$`, at most 32.
pub(crate) fn is_name(s: &str) -> bool {
    let b = s.as_bytes();
    !b.is_empty()
        && b.len() <= 32
        && b[0].is_ascii_lowercase()
        && b[b.len() - 1] != b'-'
        && !s.contains("--")
        && b.iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
}

pub(crate) fn is_id(s: &str, letter: char) -> bool {
    let mut chars = s.chars();
    chars.next() == Some(letter) && chars.next() == Some('-') && is_hex(chars.as_str(), 8)
}

pub(crate) fn is_hex(s: &str, len: usize) -> bool {
    s.len() == len && s.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn req_reg_1_stream_names() {
        for (name, kind) in [
            ("project", Project),
            ("alambique", Alambique),
            ("rules", Rules),
            ("fermento-xel", Fermento),
            ("fermento-a1-b2", Fermento),
            ("stage-s-0123abcd", Stage),
            ("task-t-0123abcd", Task),
            ("ext-lint", Ext),
        ] {
            assert_eq!(stream_kind(name), Some(kind), "{name}");
        }
        for name in [
            "Project",
            "fermento-",
            "fermento-Xel",
            "fermento-x--y",
            "stage-t-0123abcd",
            "stage-s-0123ABCD",
            "stage-s-0123abc",
            "task-s-0123abcd",
            "task-t-0123abcdd",
            "task-t_0123abcd",
            "ext-",
            "ext-a-",
            "other",
        ] {
            assert_eq!(stream_kind(name), None, "{name}");
        }
        let payload = json!({"nonce": "0".repeat(32)});
        let stage = subject_stream("stage-proposed", &payload).unwrap();
        let task = subject_stream("task-proposed", &payload).unwrap();
        assert_eq!((&stage[..8], &task[..7]), ("stage-s-", "task-t-"));
        assert_eq!(stage[8..], task[7..]);
        assert_eq!(subject_stream("task-authorized", &payload), None);
    }

    #[test]
    fn req_dom_3_alias_pattern() {
        for good in ["x", "xel", "a1", "a-b", "a1-b2-c3", &"a".repeat(32)] {
            assert!(is_name(good), "{good}");
        }
        for bad in ["", "1a", "-a", "a-", "a--b", "A", "aB", "a_b", "a.b", "é", &"a".repeat(33)] {
            assert!(!is_name(bad), "{bad}");
        }
        assert!(is_id("t-0123abcd", 't'));
        for bad in ["s-0123abcd", "t0123abcde", "t-0123abc", "t-0123abcg", "t_0123abcd", "-t0123abcd"] {
            assert!(!is_id(bad, 't'), "{bad}");
        }
    }

    #[test]
    fn policy_adopted_payload_is_its_content_digest_and_widenings() {
        let content = "[project]\nname = \"x\"\n";
        let digest = sha256_hex(content.as_bytes());
        let event = |payload: Value| {
            let actor = json!({"kind": "person", "alias": "xel", "role": "maestro"});
            let say = Some(Say { text: "Adopto.".into(), lang: "es".into() });
            let d = Draft {
                kind: "policy-adopted".into(),
                actor,
                policy: "a".repeat(64),
                instance: "i".into(),
                say,
                payload,
            };
            check(&d.build("project", 1, None), "project", 1).map(|_| ()).map_err(|e| e.0)
        };
        let h = json!({"digest": "a".repeat(64), "seq": 2});
        let ok = json!({"content": content, "digest": digest, "heads": {"task-t-0123abcd": h}, "widened": ["limits.rounds"]});
        assert_eq!(event(ok), Ok(()));
        for bad in [
            json!({}),
            json!({"content": content, "digest": digest, "heads": {}}),
            json!({"content": content, "digest": digest, "widened": []}),
            json!({"content": content, "digest": digest, "heads": {}, "widened": [""]}),
            json!({"content": content, "digest": digest, "heads": {}, "widened": [1]}),
            json!({"content": 1, "digest": digest, "heads": {}, "widened": []}),
            json!({"content": content, "digest": digest, "heads": {}, "widened": [], "x": 1}),
            json!({"content": content, "digest": digest, "heads": [], "widened": []}),
            json!({"content": content, "digest": digest, "heads": {"project": h}, "widened": []}),
            json!({"content": content, "digest": digest, "heads": {"other": h}, "widened": []}),
            json!({"content": content, "digest": digest, "heads": {"rules": {"digest": "a".repeat(64)}}, "widened": []}),
            json!({"content": content, "digest": digest, "heads": {"rules": {"digest": "a", "seq": 1}}, "widened": []}),
            json!({"content": content, "digest": digest, "heads": {"rules": {"digest": "a".repeat(64), "seq": 0}}, "widened": []}),
            json!({"content": content, "digest": digest, "heads": {"rules": {"digest": "a".repeat(64), "seq": 1, "x": 1}}, "widened": []}),
        ] {
            assert_eq!(event(bad.clone()), Err(Code::RecordVersionUnknown), "{bad}");
        }
        let other = json!({"content": "other", "digest": digest, "heads": {}, "widened": []});
        assert_eq!(event(other), Err(Code::RecordBroken));
    }

    #[test]
    fn the_bootstrap_s_payloads_are_exactly_their_fields_of_their_types() {
        let event = |kind: &str, payload: Value| {
            let d = Draft {
                kind: kind.into(),
                actor: json!({"kind": "fabrewk"}),
                policy: "a".repeat(64),
                instance: "i".into(),
                say: None,
                payload,
            };
            check(&d.build("bootstrap", 1, None), "bootstrap", 1).map(|_| ()).map_err(|e| e.0)
        };
        let entry = json!({"key": "D-001", "title": "One", "fields": [["Status", "x"]], "text": "## D-001 — One\n"});
        let opening = json!({"key": null, "title": null, "fields": [], "text": ""});
        assert_eq!((event("entry-imported", entry.clone()), event("entry-imported", opening)), (Ok(()), Ok(())));
        let bad = |field: &str, v: Value| {
            let mut p = entry.clone();
            p[field] = v;
            p
        };
        let mut extra = entry.clone();
        extra["x"] = json!(1);
        let mut short = entry.clone();
        short.as_object_mut().unwrap().remove("text");
        for p in [
            extra,
            short,
            bad("key", json!(null)),
            bad("title", json!(null)),
            bad("key", json!(1)),
            bad("text", json!(null)),
            bad("fields", json!({})),
            bad("fields", json!([["Status"]])),
            bad("fields", json!([["Status", "x", "y"]])),
            bad("fields", json!([["Status", 1]])),
            bad("fields", json!(["Status"])),
        ] {
            assert_eq!(event("entry-imported", p.clone()), Err(Code::RecordVersionUnknown), "{p}");
        }
        let files = json!([{"path": "a", "digest": "b".repeat(64)}]);
        let done = json!({"plan": "c".repeat(64), "entries": 3, "files": files});
        assert_eq!(event("bootstrap-imported", done.clone()), Ok(()));
        for (field, v) in [
            ("entries", json!(-1)),
            ("entries", json!("3")),
            ("plan", json!("c")),
            ("files", json!([{"path": "a"}])),
            ("files", json!({})),
            ("x", json!(1)),
        ] {
            let mut p = done.clone();
            p[field] = v;
            assert_eq!(event("bootstrap-imported", p.clone()), Err(Code::RecordVersionUnknown), "{p}");
        }
        let mut short = done.clone();
        short.as_object_mut().unwrap().remove("entries");
        assert_eq!(event("bootstrap-imported", short), Err(Code::RecordVersionUnknown));
        // Neither kind stands in another stream, nor another kind in this one.
        let d = Draft {
            kind: "installed".into(),
            actor: json!({"kind": "fabrewk"}),
            policy: "a".repeat(64),
            instance: "i".into(),
            say: None,
            payload: json!({"plan": "c".repeat(64), "files": []}),
        };
        assert_eq!(
            check(&d.build("bootstrap", 1, None), "bootstrap", 1).map_err(|e| e.0),
            Err(Code::RecordTransitionInvalid)
        );
        assert_eq!(stream_kind("bootstrap"), Some(Bootstrap));
    }

    #[test]
    fn req_ext_3_a_proposal_takes_an_extension_as_actor_and_a_note_only_an_extension() {
        let ext = json!({"kind": "extension", "name": "lint", "digest": "a".repeat(64)});
        let agent =
            json!({"kind": "agent", "tool": "t", "provider": "p", "modelRequested": "m", "modelObserved": null});
        let person = json!({"kind": "person", "alias": "xel", "role": "maestro"});
        let event = |kind: &str, stream: &str, actor: &Value| {
            let payload = if kind == "extension-note" { json!({"text": "Indexed."}) } else { json!({}) };
            let draft = Draft {
                kind: kind.into(),
                actor: actor.clone(),
                policy: "b".repeat(64),
                instance: "i".into(),
                say: None,
                payload,
            };
            check(&draft.build(stream, 1, None), stream, 1)
        };
        let invalid = Err((Code::RecordTransitionInvalid, "actor"));
        // A person's proposal is refused for its actor; any other actor's passes that guard (its payload is the next).
        for (actor, ok) in [(&ext, true), (&agent, true), (&json!({"kind": "fabrewk"}), true), (&person, false)] {
            let class = event("stage-proposed", "stage-s-00000000", actor);
            assert_eq!(class != invalid, ok, "{actor}: {class:?}");
        }
        assert_eq!(event("extension-note", "ext-lint", &ext), Ok(Extension));
        for actor in [&agent, &json!({"kind": "fabrewk"})] {
            assert_eq!(event("extension-note", "ext-lint", actor), invalid, "{actor}");
        }
        assert_eq!(
            event("extension-note", "project", &ext),
            Err((Code::RecordTransitionInvalid, "kind not recorded in this stream"))
        );
    }

    #[test]
    fn req_reg_2_actor_shapes() {
        let ok = [
            (json!({"kind": "person", "alias": "xel", "role": "maestro"}), Person),
            (json!({"kind": "person", "alias": "xel", "role": "supervisor"}), Person),
            (json!({"kind": "person", "alias": "xel", "role": "contributor"}), Person),
            (
                json!({"kind": "agent", "tool": "t", "provider": "p", "modelRequested": "m", "modelObserved": null}),
                Agent,
            ),
            (
                json!({"kind": "agent", "tool": "t", "provider": "p", "modelRequested": "m", "modelObserved": "o"}),
                Agent,
            ),
            (json!({"kind": "extension", "name": "lint", "digest": "a".repeat(64)}), Extension),
            (json!({"kind": "fabrewk"}), Fabrewk),
        ];
        for (actor, class) in ok {
            assert_eq!(actor_class(&actor), Some(class), "{actor}");
        }
        let bad = [
            json!({"kind": "person", "alias": "Xel", "role": "maestro"}),
            json!({"kind": "person", "alias": "xel", "role": "owner"}),
            json!({"kind": "person", "alias": "xel"}),
            json!({"kind": "person", "alias": "xel", "role": "maestro", "x": 1}),
            json!({"kind": "agent", "tool": "", "provider": "p", "modelRequested": "m", "modelObserved": null}),
            json!({"kind": "agent", "tool": "t", "provider": "", "modelRequested": "m", "modelObserved": null}),
            json!({"kind": "agent", "tool": "t", "provider": "p", "modelRequested": "", "modelObserved": null}),
            json!({"kind": "agent", "tool": "t", "provider": "p", "modelRequested": "m", "modelObserved": 1}),
            json!({"kind": "agent", "tool": "t", "provider": "p", "modelRequested": "m"}),
            json!({"kind": "extension", "name": "Lint", "digest": "a".repeat(64)}),
            json!({"kind": "extension", "name": "lint", "digest": "a".repeat(63)}),
            json!({"kind": "extension", "name": "lint"}),
            json!({"kind": "fabrewk", "x": 1}),
            json!({"kind": "robot"}),
            json!({"alias": "xel"}),
            json!("fabrewk"),
        ];
        for actor in bad {
            assert_eq!(actor_class(&actor), None, "{actor}");
        }
    }
}
