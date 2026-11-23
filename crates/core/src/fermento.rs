//! The fermento and its answer (REQ-FER-1 to REQ-FER-4, REQ-FER-8, REQ-FER-10; part 8a, D-072; formula 1c): the lines
//! `MAESTRO:` and `AGENT:` found once each outside fenced code blocks, or the separator of before 1c until its first
//! sweep converts it, the points of the maintainer's part, the payloads of the sweep and of the proposals, the
//! proposals' states derived from the record, and the answer generated from the events alone. A fence is a top-level
//! CommonMark fenced code block: one inside a list item or a quotation starts after a prefix this finder does not
//! read, and a line that opens a part, at the start of a line, is never inside one.

use crate::cli::{CATALOGUES, say};
use crate::code::{Code, Error, refuse};
use crate::detect::Program;
use crate::record::{Event, Replay, StreamKind, sha256_hex, stream_kind};
use crate::table;
use crate::task::{T, fit};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The line of the separator a fermento had before formula 1c (REQ-FER-1), read until its first sweep converts it.
pub const MARKER: &str = "<!-- fabrewk:fermento-separator v1 -->";

/// What a fermento is split into. Its maintainer's part, whose points a sweep answers, runs from `input_start` to
/// `input_end`, and everything above `input_end` is theirs; the line that opens the agent's part runs to `after`. In
/// the form before formula 1c (`old`), the maintainer's part is everything above the separator's block, which runs to
/// `after`.
#[derive(Debug, PartialEq, Eq)]
pub struct Parts {
    pub input_start: usize,
    pub input_end: usize,
    pub after: usize,
    pub old: bool,
}

impl Parts {
    /// The maintainer's part of `text`, the text this split was made of.
    pub fn input<'a>(&self, text: &'a str) -> &'a str {
        &text[self.input_start..self.input_end]
    }
}

/// The line that opens the maintainer's part (`maestro`) or the agent's (`agent`), as `lang` renders it (formula 1c
/// point 1).
pub fn line(lang: &str, part: &str) -> String {
    say(lang, &format!("fermento.{part}"), &[])
}

/// Every rendering a catalogue has of the line that opens `part`.
fn openers(part: &str) -> Vec<String> {
    let mut all: Vec<String> = CATALOGUES.iter().map(|(lang, _)| line(lang, part)).collect();
    all.sort();
    all.dedup();
    all
}

/// Whether a text holds, as a line of its own, the line that opens a part of a fermento in any catalogue or the old
/// separator's marker. Its lines are read as [`lines`] reads a fermento's: a `\r` that ends the text is no line's
/// own, since the answer writes a break after it (F1C-1).
pub(crate) fn opens_a_part(text: &str) -> bool {
    let all = [openers("maestro"), openers("agent"), vec![MARKER.to_owned()]].concat();
    text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)).any(|l| all.iter().any(|o| o == l))
}

/// `text` on one line, each control character written `\u{…}`: a name the file system gives, or a status key, never
/// breaks the answer's lines (F1C-1; as the first alambique's title, P10A-68).
fn one_line(text: &str) -> String {
    text.chars().map(|c| if c.is_control() { format!("\\u{{{:x}}}", c as u32) } else { c.to_string() }).collect()
}

/// Whether the record holds `p`'s target as other than the text the edit starts from, so that approving it is
/// refused (REQ-FER-5, REQ-FER-6; F1C-2): the project rules as the replay gives them, or the alambique's or the
/// formula's last approved digest; a target the record holds no digest of is not judged here.
fn moved(record: &Replay, p: &Proposal) -> bool {
    let base = p.payload["base"].as_str().unwrap_or_default();
    match p.payload["target"].as_str() {
        Some("rules") => crate::alambique::rules_digest(&crate::alambique::rules(record)) != base,
        Some("alambique") => {
            crate::alambique::approved(record, &crate::alambique::ALAMBIQUE).is_some_and(|d| d != base)
        }
        Some("formula") => crate::alambique::approved(record, &crate::alambique::FORMULA).is_some_and(|d| d != base),
        _ => false,
    }
}

/// A new fermento (formula 1c point 2): `header`, then the maintainer's part, empty, and the agent's line, in `lang`.
pub fn empty(lang: &str, header: &str) -> String {
    format!("{header}{}\n\n{}\n", line(lang, "maestro"), line(lang, "agent"))
}

/// The lines of `text` with the byte offset each starts at; a final line without a break is a line, and a break is
/// `\n` or `\r\n` (CommonMark), neither part of the line.
pub(crate) fn lines(text: &str) -> Vec<(usize, &str)> {
    let mut at = 0;
    text.split_inclusive('\n')
        .map(|l| {
            let start = at;
            at += l.len();
            (start, l.strip_suffix('\n').map_or(l, |l| l.strip_suffix('\r').unwrap_or(l)))
        })
        .collect()
}

/// Whether each line lies in a fenced code block, its fences included: a run of three backticks or tildes opens one
/// after at most three spaces (a backtick fence's info string holds no backtick), and a run of the same mark at least
/// as long, with only white space after it, closes it; one never closed runs to the end.
pub fn fenced(lines: &[&str]) -> Vec<bool> {
    let mut open: Option<(char, usize)> = None;
    let mut out = Vec::with_capacity(lines.len());
    for line in lines {
        let rest = line.trim_start_matches(' ');
        let run = |c: char| rest.chars().take_while(|x| *x == c).count();
        let fence = if line.len() - rest.len() <= 3 {
            ['`', '~'].into_iter().map(|c| (c, run(c))).find(|(_, n)| *n >= 3)
        } else {
            None
        };
        match (open, fence) {
            (None, Some((c, n))) if c == '~' || !rest[n..].contains('`') => {
                open = Some((c, n));
                out.push(true);
            }
            (None, _) => out.push(false),
            (Some((c, n)), Some((d, m))) if d == c && m >= n && rest[m..].trim_matches([' ', '\t']).is_empty() => {
                open = None;
                out.push(true);
            }
            (Some(_), _) => out.push(true),
        }
    }
    out
}

/// Every rendering of the separator's block a catalogue has for `alias`, as lines.
fn renderings(alias: &str) -> Vec<Vec<String>> {
    let block = |lang: &str| say(lang, "fermento.separator", &[("alias", alias)]);
    CATALOGUES.iter().map(|(lang, _)| block(lang).lines().map(str::to_owned).collect()).collect()
}

/// The block the separator stands in, as `lang` renders it (the file's line before the answer).
pub fn block(lang: &str, alias: &str) -> String {
    say(lang, "fermento.separator", &[("alias", alias)])
}

/// Splits a fermento into its parts (6.7; formula 1c point 1): the line `MAESTRO:` and then the line `AGENT:`, as a
/// catalogue renders them, each alone on its line and once outside fenced code blocks; or, before its first sweep,
/// the separator of REQ-FER-1, the marker exactly once outside fences inside one of the catalogue's renderings, and
/// no line that opens a part. Anything else stops the command with nothing written.
pub fn split(text: &str, alias: &str) -> Result<Parts, (Code, &'static str)> {
    let all = lines(text);
    let texts: Vec<&str> = all.iter().map(|l| l.1).collect();
    let fenced = fenced(&texts);
    let outside = |set: &[String]| -> Vec<usize> {
        (0..texts.len()).filter(|&i| !fenced[i] && set.iter().any(|s| s == texts[i])).collect()
    };
    let start = |i: usize| all.get(i).map_or(text.len(), |l| l.0);
    let marks = outside(&[MARKER.to_owned()]);
    let (maestro, agent) = (outside(&openers("maestro")), outside(&openers("agent")));
    if marks.is_empty() {
        return match (&maestro[..], &agent[..]) {
            ([], _) | (_, []) => {
                Err((Code::SeparatorMissing, "no MAESTRO: line, or no AGENT: line, outside code blocks"))
            }
            ([m], [a]) if m < a => {
                Ok(Parts { input_start: start(m + 1), input_end: all[*a].0, after: start(a + 1), old: false })
            }
            ([_], [_]) => Err((Code::SeparatorDamaged, "the AGENT: line stands above the MAESTRO: line")),
            _ => Err((Code::SeparatorAmbiguous, "a MAESTRO: or AGENT: line stands more than once outside code blocks")),
        };
    }
    if !maestro.is_empty() || !agent.is_empty() {
        return Err((
            Code::SeparatorAmbiguous,
            "the old separator and a MAESTRO: or AGENT: line stand outside code blocks",
        ));
    }
    let [at] = marks[..] else {
        return Err((Code::SeparatorAmbiguous, "the marker stands on more than one line outside fenced code blocks"));
    };
    for lines in renderings(alias) {
        let Some(first) = lines.iter().position(|l| l == MARKER).and_then(|i| at.checked_sub(i)) else { continue };
        if texts.get(first..first + lines.len()).is_some_and(|t| t.iter().zip(&lines).all(|(a, b)| a == b)) {
            let (input_end, after) = (all[first].0, start(first + lines.len()));
            return Ok(Parts { input_start: 0, input_end, after, old: true });
        }
    }
    Err((Code::SeparatorDamaged, "the lines around the marker are none of the catalogue's renderings"))
}

/// A numbered item of the input (REQ-FER-2): its number, the digest of its text and the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Point {
    pub number: u32,
    pub digest: String,
    pub text: String,
}

pub(crate) fn heading(line: &str) -> bool {
    let rest = line.trim_start_matches(' ');
    let hashes = rest.chars().take_while(|c| *c == '#').count();
    line.len() - rest.len() <= 3
        && (1..=6).contains(&hashes)
        && rest[hashes..].chars().next().is_none_or(|c| c == ' ' || c == '\t')
}

fn number(line: &str) -> Option<u32> {
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    let after = line.get(digits..)?.strip_prefix('.')?;
    ((1..=9).contains(&digits) && after.chars().next().is_none_or(|c| c == ' ' || c == '\t'))
        .then(|| line[..digits].parse().ok())?
}

/// The points of `input`, the text above the separator (REQ-FER-2): the top-level numbered items outside fences, each
/// running to the next point or heading.
pub fn points(input: &str) -> Vec<Point> {
    let all: Vec<&str> = lines(input).into_iter().map(|l| l.1).collect();
    let fenced = fenced(&all);
    let (mut out, mut open): (Vec<Point>, Option<(u32, Vec<&str>)>) = (Vec::new(), None);
    let mut close = |open: &mut Option<(u32, Vec<&str>)>| {
        if let Some((number, mut text)) = open.take() {
            while text.last().is_some_and(|l| l.trim().is_empty()) {
                text.pop();
            }
            let text = text.join("\n");
            out.push(Point { number, digest: sha256_hex(text.as_bytes()), text });
        }
    };
    for (i, line) in all.iter().enumerate() {
        if !fenced[i] && (heading(line) || number(line).is_some()) {
            close(&mut open);
            open = number(line).map(|n| (n, vec![*line]));
        } else if let Some((_, text)) = &mut open {
            text.push(line);
        }
    }
    close(&mut open);
    out
}

/// The unit kinds an edit replaces whole (REQ-FER-6): the formula's is its whole text (formula 1a).
const UNITS: &[&str] = &["opening", "section", "point", "rule", "formula"];
const TARGETS: &[&str] = &["alambique", "rules", "formula"];
const POINT_REF: T = T::Obj(&[("number", T::Count), ("digest", T::Hex(64))]);
const UNIT: T = T::Obj(&[("kind", T::One(UNITS)), ("?n", T::Count), ("?m", T::Count), ("text", T::Nullable(&T::Text))]);
const KEY: T = T::Obj(&[("point", T::Text), ("key", T::Text)]);
const EDIT: T = T::Obj(&[
    ("target", T::One(TARGETS)),
    ("base", T::Hex(64)),
    ("units", T::List(&UNIT)),
    ("keys", T::List(&KEY)),
    ("result", T::Hex(64)),
]);
const RECOMMENDATION: T = T::Obj(&[("point", T::Text), ("clarify", T::Text), ("destination", T::Text)]);
const SWEPT: T = T::Obj(&[("number", T::Count), ("digest", T::Hex(64)), ("recommendation", RECOMMENDATION)]);
const SKILLS: T =
    T::Obj(&[("tool", T::Text), ("listed", T::Bool), ("names", T::List(&T::Text)), ("shadows", T::List(&T::Text))]);
const HEAD: T = T::Obj(&[("seq", T::Count), ("digest", T::Hex(64))]);
const SWEEP: T = T::Obj(&[
    ("input", T::Hex(64)),
    ("points", T::List(&SWEPT)),
    ("heads", T::Map(&HEAD)),
    ("skills", T::List(&SKILLS)),
]);
const RECORDED: T = T::Obj(&[
    ("id", T::Id('p')),
    ("point", POINT_REF),
    ("target", T::One(TARGETS)),
    ("base", T::Hex(64)),
    ("units", T::List(&UNIT)),
    ("keys", T::List(&KEY)),
    ("result", T::Hex(64)),
]);
const BASELINE: T = T::Obj(&[("digest", T::Hex(64))]);
const HUNK: T =
    T::Obj(&[("from", T::Count), ("removed", T::Nullable(&T::List(&T::Value))), ("added", T::List(&T::Value))]);
const DIRECT: T = T::Obj(&[("old", T::Hex(64)), ("new", T::Hex(64)), ("difference", HUNK)]);
const IMPORTED: T = T::Obj(&[("commit", T::Commit), ("digest", T::Hex(64)), ("alias", T::Text)]);
const APPROVED: T = T::Obj(&[("old", T::Nullable(&T::Hex(64))), ("digest", T::Hex(64))]);
const CUT: T =
    T::Obj(&[("cut", T::Text), ("phase", T::Text), ("title", T::Text), ("reported", T::Bool), ("formula", T::Hex(64))]);
/// The maestro's audit of a cut reported (formula 1d point 4): it accepts it, rejects it or asks for changes.
const AUDITED: T =
    T::Obj(&[("cut", T::Text), ("verdict", T::One(&["accept", "reject", "changes"])), ("formula", T::Hex(64))]);
const INCORPORATED: T = T::Obj(&[("id", T::Id('p')), ("result", T::Hex(64)), ("?rules", T::Map(&T::Text))]);
const WITHDRAWN: T = T::Obj(&[("id", T::Id('p')), ("why", T::One(&["point-gone"]))]);
const DISCARDED: T = T::Obj(&[("id", T::Id('p'))]);
/// The integrator's answer to a sweep (REQ-FER-3), the file `sweep --answer` reads.
pub(crate) const ANSWER: T = T::Obj(&[
    ("agent", T::Obj(&[("tool", T::Text), ("provider", T::Text), ("model", T::Text)])),
    (
        "points",
        T::List(&T::Obj(&[
            ("number", T::Count),
            ("digest", T::Hex(64)),
            ("recommendation", RECOMMENDATION),
            ("?edit", EDIT),
        ])),
    ),
]);

fn invalid(why: impl Into<String>) -> Error {
    refuse(Code::AnswerInvalid, None, why)
}

/// An edit's content beyond its shape: at least one unit, each of a kind its target takes with the numbers its kind
/// needs and a text (a rule alone may be removed, with `null`), no unit twice; the formula's one unit is its text.
pub(crate) fn edit(e: &Value) -> Result<(), Error> {
    let units = e["units"].as_array().map(Vec::as_slice).unwrap_or_default();
    let (rules, formula) = (e["target"] == "rules", e["target"] == "formula");
    let mut seen = BTreeSet::new();
    for u in units {
        let (kind, n, m) = (u["kind"].as_str().unwrap_or_default(), u.get("n"), u.get("m"));
        let numbers = match kind {
            "opening" | "formula" => n.is_none() && m.is_none(),
            "point" => n.is_some() && m.is_some(),
            _ => n.is_some() && m.is_none(),
        };
        let key = (kind, n.and_then(Value::as_u64), m.and_then(Value::as_u64));
        let wrong = (kind == "rule") != rules || (kind == "formula") != formula;
        if !numbers || wrong || (u["text"].is_null() && kind != "rule") || !seen.insert(key) {
            return Err(invalid(format!(
                "units: {u} is not a unit of the {} once",
                e["target"].as_str().unwrap_or("")
            )));
        }
    }
    if units.is_empty() { Err(invalid("units: at least one")) } else { Ok(()) }
}

fn strings(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::String(s) => out.push(s.clone()),
        Value::Array(a) => a.iter().for_each(|v| strings(v, out)),
        Value::Object(o) => o.values().for_each(|v| strings(v, out)),
        _ => {}
    }
}

/// Holds a payload of a fermento's kind to its shape (`RECORD_VERSION_UNKNOWN`) and its content (`ANSWER_INVALID`);
/// other kinds pass. Content: a sweep names each point once, an edit is well formed, and no text holds a line that is
/// the separator's marker, which would make the next separator ambiguous.
pub fn check(kind: &str, p: &Value) -> Result<(), Error> {
    let schema = match kind {
        "sweep-recorded" => &SWEEP,
        "proposal-recorded" => &RECORDED,
        "proposal-withdrawn" => &WITHDRAWN,
        "proposal-discarded" => &DISCARDED,
        "proposal-incorporated" => &INCORPORATED,
        "alambique-baseline" => &BASELINE,
        "direct-edit-approved" => &DIRECT,
        "formula-imported" => &IMPORTED,
        "formula-approved" => &APPROVED,
        "cut-recorded" => &CUT,
        "cut-audited" => &AUDITED,
        _ => return Ok(()),
    };
    content(schema, kind, p)?;
    match kind {
        "sweep-recorded" => numbers(&p["points"]),
        "proposal-recorded" => edit(p),
        _ => Ok(()),
    }
}

/// Whether `kind`'s payload has its shape (schema 1 refuses it `RECORD_VERSION_UNKNOWN` otherwise); its content is
/// held on replay, with the proposal's state.
pub(crate) fn shape(kind: &str, p: &Value) -> bool {
    check(kind, p).map_or_else(|e| e.code() != Some(Code::RecordVersionUnknown), |_| true)
}

/// The answer file's content: its shape and the content of [`check`], and each point named once; every failure is
/// `ANSWER_INVALID`.
pub fn check_answer(v: &Value) -> Result<(), Error> {
    // At a command a file of the wrong shape is as invalid as one of the wrong content.
    content(&ANSWER, "answer", v).map_err(|e| match e {
        Error::Refused { code: Code::RecordVersionUnknown, path, detail } => {
            Error::Refused { code: Code::AnswerInvalid, path, detail }
        }
        other => other,
    })?;
    numbers(&v["points"])?;
    // No text opens a part of the fermento, which would make the next split ambiguous (formula 1c point 1). The record
    // holds this at the command only: events written before 1c are not read against it.
    let mut texts = Vec::new();
    strings(v, &mut texts);
    if texts.iter().any(|t| opens_a_part(t)) {
        return Err(invalid("answer: a text holds a line that opens a part of the fermento, or the old marker"));
    }
    // A recommendation, as the answer writes it, closes every fence it opens (F1C-4): `clarify` starts a paragraph,
    // while `point` and `destination` follow words on their first line, which therefore opens no fence (F1C-5).
    let recommendations = v["points"].as_array().into_iter().flatten().map(|p| &p["recommendation"]);
    let written = |r: &Value| {
        [("", "clarify"), ("x", "point"), ("x", "destination")]
            .map(|(at, k)| format!("{at}{}", r[k].as_str().unwrap_or_default()))
    };
    if recommendations.flat_map(written).any(|t| unclosed(&t)) {
        return Err(invalid("answer: a recommendation leaves a fenced code block open"));
    }
    v["points"].as_array().into_iter().flatten().filter_map(|p| p.get("edit")).try_for_each(edit)
}

fn content(schema: &T, what: &str, v: &Value) -> Result<(), Error> {
    let mut content = None;
    fit(schema, v, "payload", &mut content)
        .map_err(|at| refuse(Code::RecordVersionUnknown, None, format!("{what}: {at}: shape")))?;
    if let Some(at) = content {
        return Err(invalid(format!("{what}: {at} is not valid")));
    }
    let mut texts = Vec::new();
    strings(v, &mut texts);
    if texts.iter().any(|t| t.lines().any(|l| l == MARKER)) {
        return Err(invalid(format!("{what}: a text holds the separator's marker as a line")));
    }
    Ok(())
}

fn numbers(points: &Value) -> Result<(), Error> {
    let mut seen = BTreeSet::new();
    match points.as_array().into_iter().flatten().all(|p| seen.insert(p["number"].as_u64())) {
        true => Ok(()),
        false => Err(invalid("points: a number is given twice")),
    }
}

/// A proposal as the record derives it (section 4): where it was recorded and its state.
#[derive(Debug, Clone)]
pub struct Proposal {
    pub id: String,
    pub alias: String,
    pub state: &'static str,
    pub payload: Value,
}

fn bad(e: &Event, why: impl Into<String>) -> Error {
    refuse(Code::RecordTransitionInvalid, Some(&e.path), why)
}

/// Every proposal of the record and its state, held to the table: recorded once, in a fermento's stream; withdrawn or
/// discarded only from pending, in that same stream; incorporated only from pending, in `alambique`, `rules` or
/// `formula`.
pub fn proposals(record: &Replay) -> Result<BTreeMap<String, Proposal>, Vec<Error>> {
    let (mut out, mut errors) = (BTreeMap::new(), Vec::new());
    let fermentos = record.streams.iter().filter(|(s, _)| stream_kind(s) == Some(StreamKind::Fermento));
    let decided = record.streams.iter().filter(|(s, _)| matches!(s.as_str(), "alambique" | "rules" | "formula"));
    for (stream, events) in fermentos.chain(decided) {
        let alias = stream.strip_prefix("fermento-").unwrap_or_default();
        for e in events.iter().filter(|e| e.kind.starts_with("proposal-") || e.kind == "sweep-recorded") {
            let step = |state: Option<&str>| table::step("proposal", state, &e.kind).map_err(|x| bad(e, x.detail()));
            let mut apply = || -> Result<(), Error> {
                check(&e.kind, &e.value["payload"]).map_err(|x| match x.code() {
                    Some(Code::AnswerInvalid) => bad(e, x.detail()),
                    _ => x,
                })?;
                let id = e.value["payload"]["id"].as_str().unwrap_or_default().to_owned();
                match (e.kind.as_str(), out.get_mut(&id)) {
                    ("sweep-recorded", _) => {}
                    ("proposal-recorded", None) => {
                        let state = step(None)?.to;
                        let payload = e.value["payload"].clone();
                        out.insert(id.clone(), Proposal { id, alias: alias.to_owned(), state, payload });
                    }
                    ("proposal-recorded", Some(_)) => return Err(bad(e, format!("{id} is recorded twice"))),
                    (_, None) => return Err(bad(e, format!("{id} is no proposal"))),
                    (kind, Some(p)) => {
                        if kind != "proposal-incorporated" && p.alias != alias {
                            return Err(bad(e, format!("{id} belongs to another maintainer's fermento")));
                        }
                        p.state = step(Some(p.state))?.to;
                    }
                }
                Ok(())
            };
            errors.extend(apply().err());
        }
    }
    if errors.is_empty() { Ok(out) } else { Err(errors) }
}

/// The last sweep of `alias`'s fermento, if there is one.
pub fn last_sweep<'a>(record: &'a Replay, alias: &str) -> Option<&'a Event> {
    record.streams.get(&format!("fermento-{alias}"))?.iter().rev().find(|e| e.kind == "sweep-recorded")
}

/// Why `alias`'s last sweep did not see the end of `tasks` (task streams, all ended): it saw no head of one that is its
/// last event (REQ-TASK-6); `None` when it saw them all, or there is no task.
pub fn unswept(record: &Replay, alias: &str, tasks: &[&String]) -> Option<String> {
    let heads = last_sweep(record, alias).map(|s| &s.value["payload"]["heads"]);
    tasks.iter().find_map(|t| {
        let last = record.streams[*t].last()?;
        let seen = heads.is_some_and(|h| h[t.as_str()] == serde_json::json!({"seq": last.seq, "digest": last.digest}));
        (!seen).then(|| format!("the last sweep of {alias} predates the end of {}", &t[5..]))
    })
}

/// The first sweep of `alias` that saw the end of every one of `tasks` (see [`unswept`]): the moment from which the
/// stage was closable as far as that fermento goes; `None` when none did, or there is no task.
pub fn first_complete<'a>(record: &'a Replay, alias: &str, tasks: &[&String]) -> Option<&'a Event> {
    let events = record.streams.get(&format!("fermento-{alias}"))?;
    let saw = |s: &Event| {
        let heads = &s.value["payload"]["heads"];
        tasks.iter().all(|t| {
            let last = record.streams[*t].last();
            last.is_some_and(|l| heads[t.as_str()] == serde_json::json!({"seq": l.seq, "digest": l.digest}))
        })
    };
    events.iter().filter(|e| e.kind == "sweep-recorded").find(|s| saw(s)).filter(|_| !tasks.is_empty())
}

/// Whether a pending proposal no longer matches the input as its last sweep saw it (section 4): the point with its
/// number is gone or its text differs; the same words under another number do not count.
pub fn stale(p: &Proposal, sweep: Option<&Event>) -> bool {
    let swept = sweep.map(|s| s.value["payload"]["points"].as_array().cloned().unwrap_or_default());
    let held = swept.is_some_and(|pts| {
        pts.iter().any(|q| q["number"] == p.payload["point"]["number"] && q["digest"] == p.payload["point"]["digest"])
    });
    !held
}

/// A fence for `text` that no line of it can close: backticks, one more than its longest run, at least three.
fn fence(text: &str) -> String {
    let longest = text.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    "`".repeat((longest + 1).max(3))
}

/// The answer zone for `alias` generated from the record alone (REQ-FER-4, REQ-FER-8, PD-42), in the catalogue's
/// language `lang`: the last sweep's recommendations, the proposals still waiting with their state and the commands
/// that decide them, and the skills the tools load from outside the project.
pub fn answer(record: &Replay, alias: &str, lang: &str) -> String {
    let t = |key: &str, params: &[(&str, &str)]| say(lang, &format!("fermento.{key}"), params);
    let sweep = last_sweep(record, alias);
    let waiting: Vec<Proposal> = {
        let all = proposals(record).unwrap_or_default();
        let mut mine: Vec<Proposal> = all.into_values().filter(|p| p.alias == alias && p.state == "pending").collect();
        mine.sort_by_key(|p| (p.payload["point"]["number"].as_u64(), p.id.clone()));
        mine
    };
    let mut out = format!("## {}\n\n", t("heading", &[]));
    let payload = sweep.map(|s| &s.value["payload"]);
    let empty = Vec::new();
    let recommendations = payload.and_then(|p| p["points"].as_array()).unwrap_or(&empty);
    let skills = payload.and_then(|p| p["skills"].as_array()).unwrap_or(&empty);
    if recommendations.is_empty() && waiting.is_empty() && skills.is_empty() {
        return out + &t("none", &[]) + "\n";
    }
    for r in recommendations {
        let (n, rec) = (r["number"].to_string(), &r["recommendation"]);
        let s = |k: &str| rec[k].as_str().unwrap_or_default();
        out += &format!(
            "**{}**\n\n{}\n\n{}\n\n",
            t("point", &[("number", &n), ("point", s("point"))]),
            s("clarify"),
            t("destination", &[("destination", s("destination"))])
        );
    }
    if !waiting.is_empty() {
        out += &format!("### {}\n\n", t("proposals", &[]));
    }
    // Each proposal in prose (formula 1c point 4): what it changes, what approving it does, and the two short commands
    // that decide it, each of which asks for the maestro's words; the identifier is only in them.
    for p in &waiting {
        let n = p.payload["point"]["number"].to_string();
        let target = p.payload["target"].as_str().unwrap_or_default();
        let state = match (stale(p, sweep), moved(record, p)) {
            (true, _) => "stale",
            (false, true) => "moved",
            (false, false) => "pending",
        };
        let title = t(
            &format!("proposal.{}", if state == "pending" { "pending" } else { "stale" }),
            &[("number", &n), ("target", &t(&format!("target.{target}"), &[]))],
        );
        out += &format!("**{title}**\n\n{}\n\n", t("changes", &[]));
        for u in p.payload["units"].as_array().into_iter().flatten() {
            let (kind, num) = (u["kind"].as_str().unwrap_or_default(), |k: &str| u[k].to_string());
            let params = [("n", num("n")), ("m", num("m"))];
            let params: Vec<(&str, &str)> = params.iter().map(|(k, v)| (*k, v.as_str())).collect();
            match u["text"].as_str() {
                Some(text) => {
                    out += &format!("{}\n\n{f}\n{text}\n{f}\n\n", t(&format!("unit.{kind}"), &params), f = fence(text));
                }
                None => out += &format!("{}\n\n", t("unit.rule-removed", &params)),
            }
        }
        for k in p.payload["keys"].as_array().into_iter().flatten() {
            out += &format!(
                "{}\n\n",
                t(
                    "key",
                    &[
                        ("point", &one_line(k["point"].as_str().unwrap_or_default())),
                        ("key", &one_line(k["key"].as_str().unwrap_or_default()))
                    ]
                )
            );
        }
        out += &match state {
            "pending" => format!(
                "{} {}\n\n    fabrewk approve {id}\n    fabrewk discard {id}\n\n",
                t(&format!("effect.{target}"), &[]),
                t("decide", &[]),
                id = p.id
            ),
            "stale" => format!("{}\n\n    fabrewk discard {}\n\n", t("decide-stale", &[]), p.id),
            _ => format!("{}\n\n    fabrewk discard {}\n\n", t(&format!("moved.{target}"), &[]), p.id),
        };
    }
    if !skills.is_empty() {
        out += &format!("### {}\n\n{}\n\n", t("skills", &[]), t("skills-about", &[]));
    }
    for s in skills {
        let names: Vec<String> =
            s["names"].as_array().into_iter().flatten().filter_map(Value::as_str).map(one_line).collect();
        let tool = s["tool"].as_str().unwrap_or_default();
        out += &match (s["listed"].as_bool(), names.is_empty()) {
            (Some(true), false) => format!("- {}\n", t("skill-names", &[("tool", tool), ("names", &names.join(", "))])),
            (Some(true), true) => format!("- {}\n", t("skill-none", &[("tool", tool)])),
            _ => format!("- {}\n", t("skill-unknown", &[("tool", tool)])),
        };
        for n in s["shadows"].as_array().into_iter().flatten().filter_map(Value::as_str) {
            out += &format!("  - {}\n", t("skill-shadow", &[("tool", tool), ("name", &one_line(n))]));
        }
    }
    out
}

/// The names of the skills a folder holds: its subdirectories and links, by name, never opened; an absent folder
/// holds none. At most 512, in order.
pub fn names(dir: &Path) -> std::io::Result<BTreeSet<String>> {
    let entries = match std::fs::read_dir(dir) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeSet::new()),
        other => other?,
    };
    let mut out = BTreeSet::new();
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name().into_string().ok().filter(|n| !n.starts_with('.'));
        if let Some(name) = name.filter(|_| entry.file_type().is_ok_and(|t| t.is_dir() || t.is_symlink())) {
            out.insert(name);
        }
    }
    Ok(out.into_iter().take(512).collect())
}

/// The skills the tools load from outside the project (REQ-FER-10): for each built-in module that declares folders
/// under the user's home, the names it finds, whether every folder could be listed, and which names an approved skill
/// of `.brewstillery/skills/` also bears. Nothing is opened or changed.
pub fn skills(modules: &[Program], home: Option<&Path>, domain: &Path) -> Value {
    let approved = if crate::code::unlinked(domain, "skills") {
        names(&domain.join("skills")).unwrap_or_default()
    } else {
        BTreeSet::new()
    };
    let mut out = Vec::new();
    for module in modules.iter().filter(|m| !m.skills.is_empty()) {
        let (mut found, mut listed) = (BTreeSet::new(), true);
        for dir in module.skills {
            match home.map(|h| names(&h.join(dir))) {
                Some(Ok(n)) => found.extend(n),
                _ => listed = false,
            }
        }
        // Each name is recorded on one line: a folder's name with a line break would otherwise put a line in the
        // event that breaks the fermento, or the marker the replay refuses (F1C-1).
        let shadows: Vec<String> = found.intersection(&approved).map(|n| one_line(n)).collect();
        let found: Vec<String> = found.iter().map(|n| one_line(n)).collect();
        out.push(json!({"tool": module.executable, "listed": listed, "names": found, "shadows": shadows}));
    }
    json!(out)
}

/// The text of a fermento at `path` (REQ-FER-9): a regular file reached by no link, valid UTF-8.
pub fn read(domain: &Path, alias: &str) -> Result<String, Error> {
    let path = domain.join(alias).join("fermento.md");
    let missing = |why: &str| refuse(Code::FermentoMissing, Some(&path), why.to_owned());
    match std::fs::symlink_metadata(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(missing("there is no fermento.md")),
        Err(e) => return Err(crate::code::io_at(&path)(e)),
        Ok(m) if !m.is_file() || !crate::code::unlinked(domain, &format!("{alias}/fermento.md")) => {
            return Err(missing("not a regular file, or reached through a link"));
        }
        Ok(_) => {}
    }
    let bytes = std::fs::read(&path).map_err(crate::code::io_at(&path))?;
    String::from_utf8(bytes).map_err(|_| refuse(Code::SeparatorDamaged, Some(&path), "not valid UTF-8"))
}

/// A fermento read and split: its text and where its parts begin and end.
pub fn open(domain: &Path, alias: &str) -> Result<(String, Parts), Error> {
    let text = read(domain, alias)?;
    let path = domain.join(alias).join("fermento.md");
    let parts = split(&text, alias).map_err(|(code, why)| refuse(code, Some(&path), why))?;
    Ok((text, parts))
}

/// The digest of a fermento's input: everything above the separator's block.
pub fn input_digest(text: &str, parts: &Parts) -> String {
    sha256_hex(&text.as_bytes()[..parts.input_end])
}

/// The fermento as it stands, split, once its input still has the digest `digest`; `INPUT_CHANGED` otherwise.
pub fn current(domain: &Path, alias: &str, digest: &str) -> Result<(String, Parts), Error> {
    let (text, parts) = open(domain, alias)?;
    if input_digest(&text, &parts) != digest {
        let path = domain.join(alias).join("fermento.md");
        return Err(refuse(Code::InputChanged, Some(&path), "the input changed while the command ran"));
    }
    Ok((text, parts))
}

/// The fermento with its answer replaced by `answer` and its input as it was (REQ-FER-3); `INPUT_CHANGED` when the
/// input's digest is no longer `digest`. A fermento of the old form is converted (formula 1c point 3): the line
/// `MAESTRO:` above its input, kept byte for byte, and the line `AGENT:` in place of the separator's block, both as
/// `lang` renders them. What is written is split again first: its maintainer's part must be the input as it stood.
pub fn compose(domain: &Path, alias: &str, digest: &str, lang: &str, answer: &str) -> Result<Vec<u8>, Error> {
    let (text, parts) = current(domain, alias, digest)?;
    let why = "the answer would not leave the maintainer's part as it stands under the line MAESTRO:";
    let path = domain.join(alias).join("fermento.md");
    composed(&text, &parts, alias, lang, answer)
        .map(String::into_bytes)
        .ok_or_else(|| refuse(Code::SeparatorDamaged, Some(&path), why))
}

/// The text [`compose`] writes for `text`, split as `parts`, and `answer`; `None` when it would not split in the new
/// form with the same maintainer's part. A sweep composes it before writing anything (F1C-4).
pub fn composed(text: &str, parts: &Parts, alias: &str, lang: &str, answer: &str) -> Option<String> {
    let head = match parts.old {
        true => format!("{}\n{}{}\n", line(lang, "maestro"), &text[..parts.input_end], line(lang, "agent")),
        false => text[..parts.after].to_owned(),
    };
    let out = format!("{head}{}\n{answer}", if head.ends_with('\n') { "" } else { "\n" });
    split(&out, alias).ok().filter(|p| !p.old && p.input(&out) == parts.input(text)).map(|_| out)
}

/// Whether a text leaves a fenced code block open, which would hold whatever the answer writes after it.
fn unclosed(text: &str) -> bool {
    let mut all: Vec<&str> = text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)).collect();
    all.push("");
    fenced(&all).last() == Some(&true)
}

/// A sweep's payload from what it saw (REQ-FER-3, REQ-FER-10).
pub fn sweep_payload(input: &str, points: &Value, heads: Value, skills: Value) -> Value {
    json!({"input": input, "points": points, "heads": heads, "skills": skills})
}
