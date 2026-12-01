//! The fermento and its answer (REQ-FER-1 to REQ-FER-4, REQ-FER-8, REQ-FER-10; part 8a, D-072; formulas 1c and 1e):
//! the headings `## Maestro [input]` and `## Agent [output]` found once each outside fenced code blocks, or the lines
//! of 1c or the separator of before it until a first sweep converts them, the payloads of the sweep and of the
//! proposals, the proposals' states derived from the record, the answer generated from the events alone, and the
//! skills the tools load from outside the project, which `check` and `status` show. A fence is a top-level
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

/// The form a fermento is in: the headings of formula 1e, the lines of 1c, or the separator of before 1c; a sweep
/// converts the last two once (formula 1e point 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    Headings,
    Lines,
    Marker,
}

/// What a fermento is split into. Its maintainer's part, whose ideas a sweep answers, runs from `input_start` to
/// `input_end`, and everything above `input_end` is theirs; the line that opens it starts at `head`, and the one that
/// opens the agent's part runs to `after`. In the form before formula 1c, the maintainer's part is everything above
/// the separator's block, which runs to `after`.
#[derive(Debug, PartialEq, Eq)]
pub struct Parts {
    pub head: usize,
    pub input_start: usize,
    pub input_end: usize,
    pub after: usize,
    pub form: Form,
}

impl Parts {
    /// The maintainer's part of `text`, the text this split was made of.
    pub fn input<'a>(&self, text: &'a str) -> &'a str {
        &text[self.input_start..self.input_end]
    }
}

/// The heading that opens the maintainer's part (`maestro`) or the agent's (`agent`), as `lang` renders it (formula
/// 1e point 1).
pub fn line(lang: &str, part: &str) -> String {
    say(lang, &format!("fermento.{part}"), &[])
}

/// Every rendering a catalogue has of the heading that opens `part`, or, for [`Form::Lines`], the lines 1c wrote.
fn openers(part: &str, form: Form) -> Vec<String> {
    let mut all: Vec<String> = match form {
        Form::Headings => CATALOGUES.iter().map(|(lang, _)| line(lang, part)).collect(),
        _ if part == "maestro" => vec!["MAESTRO:".into()],
        _ => vec!["AGENTE:".into(), "AGENT:".into()],
    };
    all.sort();
    all.dedup();
    all
}

/// Whether a text holds, as a line of its own, what opens a part of a fermento in any form and catalogue, or the old
/// separator's marker. Its lines are read as [`lines`] reads a fermento's: a `\r` that ends the text is no line's
/// own, since the answer writes a break after it (F1C-1).
pub(crate) fn opens_a_part(text: &str) -> bool {
    let all = [Form::Headings, Form::Lines].map(|f| [openers("maestro", f), openers("agent", f)].concat()).concat();
    let all = [all, vec![MARKER.to_owned()]].concat();
    text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)).any(|l| all.iter().any(|o| o == l))
}

/// `text` on one line, each control character written `\u{…}`: a name the file system gives, or a status key, never
/// breaks the answer's lines (F1C-1; as the first alambique's title, P10A-68).
pub(crate) fn one_line(text: &str) -> String {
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
        // An extension's: the skill's version last approved, or the policy in force (formula 1g point 2).
        Some("extensions") if p.payload["units"][0]["kind"] != "declaration" => {
            let u = &p.payload["units"][0];
            let name = format!(
                "{}/{}",
                crate::globals::folder(u["kind"].as_str().unwrap_or_default()),
                one_line(u["name"].as_str().unwrap_or_default())
            );
            // One never approved has moved from nothing the record can tell (F1G-16).
            crate::globals::pins(record).get(&name).is_some_and(|d| d != base)
        }
        Some("extensions") => crate::settings::in_force(record).ok().flatten().is_some_and(|p| p.digest != base),
        _ => false,
    }
}

/// A new fermento (formulas 1c point 2, 1e point 1): `header`, then the maintainer's part, empty, and the agent's,
/// each under its heading in `lang`.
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

/// Splits a fermento into its parts (6.7; formulas 1c and 1e point 1): the heading of the maintainer's part and then
/// the agent's, as a catalogue renders them, each alone on its line and once outside fenced code blocks; or, until a
/// sweep converts it, the lines of 1c, as the headings are found; or the separator of REQ-FER-1, the marker exactly
/// once outside fences inside one of the catalogue's renderings. The openers of two forms outside fences are
/// ambiguous, whichever stands in the other's part (F1E-8); anything else stops the command with nothing written.
pub fn split(text: &str, alias: &str) -> Result<Parts, (Code, &'static str)> {
    let all = lines(text);
    let texts: Vec<&str> = all.iter().map(|l| l.1).collect();
    let fenced = fenced(&texts);
    let outside = |set: &[String]| -> Vec<usize> {
        (0..texts.len()).filter(|&i| !fenced[i] && set.iter().any(|s| s == texts[i])).collect()
    };
    let start = |i: usize| all.get(i).map_or(text.len(), |l| l.0);
    let marks = outside(&[MARKER.to_owned()]);
    let found = |f: Form| [openers("maestro", f), openers("agent", f)].map(|o| outside(&o));
    let forms = [found(Form::Headings), found(Form::Lines), [marks.clone(), vec![]]];
    if forms.iter().filter(|[m, a]| !m.is_empty() || !a.is_empty()).count() > 1 {
        return Err((Code::SeparatorAmbiguous, "the openers of two forms of the fermento stand outside code blocks"));
    }
    for (form, [maestro, agent]) in [Form::Headings, Form::Lines].into_iter().zip(forms) {
        return match (&maestro[..], &agent[..]) {
            ([], []) => continue,
            ([], _) | (_, []) => {
                Err((Code::SeparatorMissing, "no Maestro heading, or no Agent heading, outside code blocks"))
            }
            ([m], [a]) if m < a => Ok(Parts {
                head: all[*m].0,
                input_start: start(m + 1),
                input_end: all[*a].0,
                after: start(a + 1),
                form,
            }),
            ([_], [_]) => Err((Code::SeparatorDamaged, "the Agent heading stands above the Maestro heading")),
            _ => {
                Err((Code::SeparatorAmbiguous, "a Maestro or Agent heading stands more than once outside code blocks"))
            }
        };
    }
    let [at] = marks[..] else {
        return Err(match marks.len() {
            0 => (Code::SeparatorMissing, "no Maestro heading, or no Agent heading, outside code blocks"),
            _ => (Code::SeparatorAmbiguous, "the marker stands on more than one line outside fenced code blocks"),
        });
    };
    for lines in renderings(alias) {
        let Some(first) = lines.iter().position(|l| l == MARKER).and_then(|i| at.checked_sub(i)) else { continue };
        if texts.get(first..first + lines.len()).is_some_and(|t| t.iter().zip(&lines).all(|(a, b)| a == b)) {
            let (input_end, after) = (all[first].0, start(first + lines.len()));
            return Ok(Parts { head: 0, input_start: 0, input_end, after, form: Form::Marker });
        }
    }
    Err((Code::SeparatorDamaged, "the lines around the marker are none of the catalogue's renderings"))
}

pub(crate) fn heading(line: &str) -> bool {
    let rest = line.trim_start_matches(' ');
    let hashes = rest.chars().take_while(|c| *c == '#').count();
    line.len() - rest.len() <= 3
        && (1..=6).contains(&hashes)
        && rest[hashes..].chars().next().is_none_or(|c| c == ' ' || c == '\t')
}

/// The unit kinds an edit replaces whole (REQ-FER-6): the formula's is its whole text (formula 1a); an extension's is
/// one skill, its files, or one declaration, the project file's table (formula 1g point 2).
const UNITS: &[&str] = &["opening", "section", "point", "rule", "formula", "skill", "declaration", "agent"];
const TARGETS: &[&str] = &["alambique", "rules", "formula", "extensions"];
const POINT_REF: T = T::Obj(&[("number", T::Count), ("digest", T::Hex(64))]);
const FILE: T = T::Obj(&[("path", T::Text), ("text", T::Copied)]);
/// What a maestro reads before approving an extension (formula 1g point 2).
const ASSESSMENT: T =
    T::Obj(&[("permissions", T::Text), ("provenance", T::Text), ("version", T::Text), ("effects", T::Text)]);
const UNIT: T = T::Obj(&[
    ("kind", T::One(UNITS)),
    ("?n", T::Count),
    ("?m", T::Count),
    ("?name", T::Text),
    ("?files", T::Nullable(&T::List(&FILE))),
    ("?assessment", ASSESSMENT),
    ("?table", T::One(&crate::globals::TABLES)),
    ("text", T::Nullable(&T::Text)),
]);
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
/// An idea a sweep answered (formula 1e point 3): the digest of the maintainer's text it was given as, never the text.
const IDEA: T = T::Obj(&[("idea", T::Hex(64)), ("recommendation", RECOMMENDATION)]);
const SKILLS: T =
    T::Obj(&[("tool", T::Text), ("listed", T::Bool), ("names", T::List(&T::Text)), ("shadows", T::List(&T::Text))]);
const HEAD: T = T::Obj(&[("seq", T::Count), ("digest", T::Hex(64))]);
/// A sweep's payload: before formula 1e, its numbered points and the skills it saw; since, the ideas it answered.
const SWEEP: T = T::Obj(&[
    ("input", T::Hex(64)),
    ("?points", T::List(&SWEPT)),
    ("?ideas", T::List(&IDEA)),
    ("heads", T::Map(&HEAD)),
    ("?skills", T::List(&SKILLS)),
]);
/// The words a maestro asked for an edit with in the chat, kept with the proposal (formula 1f point 5).
const ASKED: T = T::Obj(&[("text", T::Text), ("lang", T::Tag)]);
/// A proposal, tied before formula 1e to a numbered point, since to the digest of the idea it answers, and since 1f, when
/// it comes from the chat, to the words that asked for it.
const RECORDED: T = T::Obj(&[
    ("id", T::Id('p')),
    ("?point", POINT_REF),
    ("?idea", T::Hex(64)),
    ("?asked", ASKED),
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
/// A cut opened or reported; a report keeps the digest of each phase's subagent standing (formula 1g point 8).
const CUT: T = T::Obj(&[
    ("cut", T::Text),
    ("phase", T::Text),
    ("title", T::Text),
    ("reported", T::Bool),
    ("formula", T::Hex(64)),
    ("?agents", T::Map(&T::Hex(64))),
]);
/// The maestro's audit of a cut reported (formula 1d point 4): it accepts it, rejects it or asks for changes.
const AUDITED: T =
    T::Obj(&[("cut", T::Text), ("verdict", T::One(&["accept", "reject", "changes"])), ("formula", T::Hex(64))]);
const INCORPORATED: T =
    T::Obj(&[("id", T::Id('p')), ("result", T::Hex(64)), ("?rules", T::Map(&T::Text)), ("?name", T::Text)]);
/// A proposal withdrawn: before formula 1e, because its point was gone; since, because the integrator's answer says so.
const WITHDRAWN: T = T::Obj(&[("id", T::Id('p')), ("why", T::One(&["point-gone", "answer"]))]);
const DISCARDED: T = T::Obj(&[("id", T::Id('p'))]);
/// The integrator's answer to a sweep (REQ-FER-3; formula 1e point 3), the file `sweep --answer` reads: each idea as
/// a passage of the maintainer's text, in the order the integrator gives them, and the proposals it withdraws.
pub(crate) const ANSWER: T = T::Obj(&[
    ("agent", T::Obj(&[("tool", T::Text), ("provider", T::Text), ("model", T::Text)])),
    ("ideas", T::List(&T::Obj(&[("idea", T::Text), ("recommendation", RECOMMENDATION), ("?edit", EDIT)]))),
    ("?withdraw", T::List(&T::Id('p'))),
]);
/// The file `propose` reads for an edit a maestro asked for in the chat (formula 1f point 5): who asked, in what words,
/// and the edit drafted, with no fermento's idea.
pub(crate) const CHAT: T = T::Obj(&[
    ("agent", T::Obj(&[("tool", T::Text), ("provider", T::Text), ("model", T::Text)])),
    ("asked", T::Obj(&[("alias", T::Text), ("text", T::Text), ("lang", T::Tag)])),
    ("edit", EDIT),
]);

fn invalid(why: impl Into<String>) -> Error {
    refuse(Code::AnswerInvalid, None, why)
}

/// An edit's content beyond its shape: at least one unit, each of a kind its target takes with the numbers its kind
/// needs and a text (a rule alone may be removed, with `null`), no unit twice; the formula's one unit is its text, and
/// an extension's is one skill or one declaration (formula 1g point 2, [`extension`]).
pub(crate) fn edit(e: &Value) -> Result<(), Error> {
    let units = e["units"].as_array().map(Vec::as_slice).unwrap_or_default();
    let (rules, formula, ext) = (e["target"] == "rules", e["target"] == "formula", e["target"] == "extensions");
    if ext {
        return extension(units);
    }
    let mut seen = BTreeSet::new();
    for u in units {
        let (kind, n, m) = (u["kind"].as_str().unwrap_or_default(), u.get("n"), u.get("m"));
        let numbers = match kind {
            "opening" | "formula" => n.is_none() && m.is_none(),
            "point" => n.is_some() && m.is_some(),
            _ => n.is_some() && m.is_none(),
        };
        let key = (kind, n.and_then(Value::as_u64), m.and_then(Value::as_u64));
        let extra = ["name", "files", "assessment", "table"].iter().any(|k| u.get(*k).is_some());
        let wrong = (kind == "rule") != rules || (kind == "formula") != formula || UNITS[5..].contains(&kind) || extra;
        if !numbers || wrong || (u["text"].is_null() && kind != "rule") || !seen.insert(key) {
            return Err(invalid(format!(
                "units: {u} is not a unit of the {} once",
                e["target"].as_str().unwrap_or("")
            )));
        }
    }
    if units.is_empty() { Err(invalid("units: at least one")) } else { Ok(()) }
}

/// An extension's one unit (formula 1g point 2): its name, a plain name; its assessment; and either a skill's files,
/// each at a plain path once, `SKILL.md` among them (`null` removes the skill), or a declaration's table, its header
/// `[<table>.<name>]` its only one, `<table>` a global extension's (`globals`, when absent), a model's, a profile's or a
/// check's
/// (formula 1h point 2; `null` removes it).
fn extension(units: &[Value]) -> Result<(), Error> {
    let [u] = units else { return Err(invalid("units: an extension's edit has one unit")) };
    let name = u["name"].as_str().filter(|n| crate::record::is_name(n));
    let kind = u["kind"].as_str().unwrap_or_default();
    let ok = match (kind, name) {
        (_, None) => false,
        _ if u.get("assessment").is_none() || u.get("n").is_some() || u.get("m").is_some() => false,
        ("skill" | "agent", _) if !u["text"].is_null() || u.get("files").is_none() || u.get("table").is_some() => false,
        // A permanent subagent is one file, `AGENT.md` (formula 1g point 8).
        ("agent", _) => u["files"].as_array().is_none_or(|f| f.len() == 1 && f[0]["path"] == "AGENT.md"),
        ("skill", _) => u["files"].as_array().is_none_or(|files| {
            let paths: Vec<&str> = files.iter().filter_map(|f| f["path"].as_str()).collect();
            let once = paths.iter().collect::<BTreeSet<_>>().len() == paths.len();
            // No path is a folder of another (F1G-17).
            let nested = paths.iter().any(|p| paths.iter().any(|q| q.starts_with(&format!("{p}/"))));
            once && !nested && paths.contains(&"SKILL.md") && paths.iter().all(|p| crate::globals::plain(p))
        }),
        ("declaration", Some(_)) if u.get("files").is_none() => u["text"].as_str().is_none_or(|t| {
            let headers: Vec<&str> = t.lines().map(str::trim).filter(|l| l.starts_with('[')).collect();
            // Its header first: no key before it falls into the table above (F1G-2).
            let first = t.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with('#'));
            headers == [format!("[{}]", crate::globals::table(u))] && first == Some(headers[0])
        }),
        _ => false,
    };
    // No credential enters the record, which travels with the project, even before an approval (F1G-11).
    let texts = u["files"].as_array().into_iter().flatten().map(|f| &f["text"]).chain([&u["text"]]);
    let assessed = u["assessment"].as_object().into_iter().flatten().map(|(_, v)| v);
    let homes = if kind == "declaration" { 2 } else { 1 };
    let ok = ok && !texts.chain(assessed).filter_map(Value::as_str).any(|t| crate::settings::suspect(t, homes));
    let why = "units: not one skill (SKILL.md among its files, each at a plain path once) or one declaration (its \
               table alone), with a plain name and an assessment";
    if ok { Ok(()) } else { Err(invalid(why)) }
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
    content(schema, kind, &unworded(p))?;
    match kind {
        // Tied to a numbered point before formula 1e, to an idea since, or to the words asked in the chat since 1f, to
        // one of them alone (F1E-4).
        "proposal-recorded" if ["point", "idea", "asked"].iter().filter(|k| p.get(**k).is_some()).count() != 1 => {
            Err(invalid("proposal: tied to a point, an idea or the words asked, once"))
        }
        "sweep-recorded" if p.get("points").is_some() == p.get("ideas").is_some() => {
            Err(invalid("sweep: its points or its ideas, once"))
        }
        "sweep-recorded" => numbers(&p["points"], "number").and_then(|_| numbers(&p["ideas"], "idea")),
        "proposal-recorded" => edit(p),
        _ => Ok(()),
    }
}

/// Whether `kind`'s payload has its shape (schema 1 refuses it `RECORD_VERSION_UNKNOWN` otherwise); its content is
/// held on replay, with the proposal's state.
pub(crate) fn shape(kind: &str, p: &Value) -> bool {
    check(kind, p).map_or_else(|e| e.code() != Some(Code::RecordVersionUnknown), |_| true)
}

/// `v` with the words asked in the chat left out of the checks of its texts: they are kept as said, the old marker's
/// line included, since the answer shows them on one line and they never break the fermento (F1F-6).
fn unworded(v: &Value) -> Value {
    let mut v = v.clone();
    if let Some(w) = v.get_mut("asked").and_then(|a| a.get_mut("text")) {
        *w = w.as_str().map_or(w.clone(), |t| json!(t.replace(MARKER, "marker")));
    }
    v
}

/// The file of an edit asked in the chat: its shape and its edit's content; every failure is `ANSWER_INVALID`.
pub fn check_chat(given: &Value) -> Result<(), Error> {
    content(&CHAT, "file", &unworded(given)).map_err(|e| refuse(Code::AnswerInvalid, None, e.detail()))?;
    edit(&given["edit"])
}

/// The answer file's content: its shape and the content of [`check`], and each idea given once; every failure is
/// `ANSWER_INVALID`.
pub fn check_answer(given: &Value) -> Result<(), Error> {
    numbers(&given["ideas"], "idea")?;
    let mut seen = BTreeSet::new();
    if !given["withdraw"].as_array().into_iter().flatten().all(|id| seen.insert(id.to_string())) {
        return Err(invalid("withdraw: a proposal given twice"));
    }
    // An idea's text is the maintainer's, held against their input and never written: the checks of what the answer
    // writes leave it out (formula 1e point 3).
    let mut v = given.clone();
    // Only a text is left out, so that an idea of another type is still refused by the shape (F1E-9).
    let text = |t: &mut Value| t.is_string().then(|| *t = json!("idea"));
    let ideas = v.get_mut("ideas").and_then(Value::as_array_mut);
    ideas.into_iter().flatten().for_each(|i| _ = i.get_mut("idea").and_then(text));
    let v = &v;
    // At a command a file of the wrong shape is as invalid as one of the wrong content.
    content(&ANSWER, "answer", v).map_err(|e| match e {
        Error::Refused { code: Code::RecordVersionUnknown, path, detail } => {
            Error::Refused { code: Code::AnswerInvalid, path, detail }
        }
        other => other,
    })?;
    // No text opens a part of the fermento, which would make the next split ambiguous (formula 1c point 1). The record
    // holds this at the command only: events written before 1c are not read against it.
    let mut texts = Vec::new();
    strings(v, &mut texts);
    if texts.iter().any(|t| opens_a_part(t)) {
        return Err(invalid("answer: a text holds a line that opens a part of the fermento, or the old marker"));
    }
    // A recommendation, as the answer writes it, closes every fence it opens (F1C-4): `clarify` starts a paragraph,
    // while `point` and `destination` follow words on their first line, which therefore opens no fence (F1C-5).
    let recommendations = v["ideas"].as_array().into_iter().flatten().map(|p| &p["recommendation"]);
    let written = |r: &Value| {
        [("", "clarify"), ("x", "point"), ("x", "destination")]
            .map(|(at, k)| format!("{at}{}", r[k].as_str().unwrap_or_default()))
    };
    if recommendations.flat_map(written).any(|t| unclosed(&t)) {
        return Err(invalid("answer: a recommendation leaves a fenced code block open"));
    }
    v["ideas"].as_array().into_iter().flatten().filter_map(|p| p.get("edit")).try_for_each(edit)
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

/// Refuses a list in which two items give the same `field`: a point's number, or an idea.
fn numbers(items: &Value, field: &str) -> Result<(), Error> {
    let mut seen = BTreeSet::new();
    match items.as_array().into_iter().flatten().all(|p| seen.insert(p[field].to_string())) {
        true => Ok(()),
        false => Err(invalid(format!("{field}: given twice"))),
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
    let decided =
        record.streams.iter().filter(|(s, _)| matches!(s.as_str(), "alambique" | "rules" | "formula" | "project"));
    for (stream, events) in fermentos.chain(decided) {
        let alias = stream.strip_prefix("fermento-").unwrap_or_default();
        // An adoption that names a proposal incorporates it: a declaration's approval (formula 1g point 2).
        let adopts = |e: &Event| e.kind == "policy-adopted" && e.value["payload"].get("proposal").is_some();
        for e in events.iter().filter(|e| e.kind.starts_with("proposal-") || e.kind == "sweep-recorded" || adopts(e)) {
            let kind = if adopts(e) { "proposal-incorporated" } else { e.kind.as_str() };
            let step = |state: Option<&str>| table::step("proposal", state, kind).map_err(|x| bad(e, x.detail()));
            let mut apply = || -> Result<(), Error> {
                check(&e.kind, &e.value["payload"]).map_err(|x| match x.code() {
                    Some(Code::AnswerInvalid) => bad(e, x.detail()),
                    _ => x,
                })?;
                let id = e.value["payload"][if adopts(e) { "proposal" } else { "id" }].as_str().unwrap_or_default();
                let id = id.to_owned();
                match (kind, out.get_mut(&id)) {
                    ("sweep-recorded", _) => {}
                    ("proposal-recorded", None) => {
                        let state = step(None)?.to;
                        let payload = e.value["payload"].clone();
                        // An extension's identifier is its content's, as it was recorded, assessment included: no other
                        // proposal is taken for the one a maestro approved (F1G-28); the others bind their result.
                        let mut bare = payload.clone();
                        bare.as_object_mut().map(|o| o.remove("id"));
                        let whole = crate::record::subject_digest(&json!({"fermento": alias, "proposal": bare}));
                        if payload["target"] == "extensions" && whole.is_none_or(|d| id != format!("p-{}", &d[..8])) {
                            return Err(bad(e, format!("{id} is not the identifier of its content")));
                        }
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

/// The title of the idea `p` answers (formula 1e point 3): the recommendation the last sweep that answered that idea
/// gave it, by the digest of its text, or, for a proposal recorded before 1e, by its numbered point; for one asked in
/// the chat, the words that asked for it (formula 1f point 5).
fn about(record: &Replay, alias: &str, p: &Proposal) -> String {
    // As code, so that the Markdown of the words shows as written and hides none of them (F1F-7).
    if let Some(words) = p.payload["asked"]["text"].as_str().map(one_line) {
        let f = "`".repeat(words.split(|c| c != '`').map(str::len).max().unwrap_or(0) + 1);
        return format!("{f} {words} {f}");
    }
    let events = record.streams.get(&format!("fermento-{alias}")).into_iter().flatten();
    let (idea, point) = (&p.payload["idea"], &p.payload["point"]);
    let given = |s: &Event| -> Option<String> {
        let (ideas, points) = (&s.value["payload"]["ideas"], &s.value["payload"]["points"]);
        let by_idea = ideas.as_array().into_iter().flatten().find(|i| !idea.is_null() && i["idea"] == *idea);
        let by_point = points
            .as_array()
            .into_iter()
            .flatten()
            .find(|q| !point.is_null() && q["number"] == point["number"] && q["digest"] == point["digest"]);
        by_idea.or(by_point).and_then(|r| r["recommendation"]["point"].as_str()).map(one_line)
    };
    events.rev().filter(|e| e.kind == "sweep-recorded").find_map(given).unwrap_or_default()
}

/// A fence for `text` that no line of it can close: backticks, one more than its longest run, at least three.
fn fence(text: &str) -> String {
    let longest = text.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    "`".repeat((longest + 1).max(3))
}

/// The answer zone for `alias` generated from the record alone (REQ-FER-4, REQ-FER-8, PD-42; formula 1e points 3 and
/// 5), in the catalogue's language `lang`: the last sweep's recommendations, in the order it gave them, and the
/// proposals still waiting with their state and the commands that decide them; nothing else.
pub fn answer(record: &Replay, alias: &str, lang: &str) -> String {
    let t = |key: &str, params: &[(&str, &str)]| say(lang, &format!("fermento.{key}"), params);
    let sweep = last_sweep(record, alias);
    let all = proposals(record).unwrap_or_default();
    let mine: Vec<&Proposal> = all.values().filter(|p| p.alias == alias).collect();
    let waiting: Vec<&Proposal> = mine.iter().copied().filter(|p| p.state == "pending").collect();
    let empty = Vec::new();
    let ideas = sweep.and_then(|s| s.value["payload"]["ideas"].as_array()).unwrap_or(&empty);
    if ideas.is_empty() && waiting.is_empty() {
        return t("none", &[]) + "\n";
    }
    let mut out = String::new();
    for (i, r) in ideas.iter().enumerate() {
        let (n, rec) = ((i + 1).to_string(), &r["recommendation"]);
        let s = |k: &str| rec[k].as_str().unwrap_or_default();
        out += &format!(
            "**{}**\n\n{}\n\n{}\n\n",
            t("point", &[("number", &n), ("point", s("point"))]),
            s("clarify"),
            t("destination", &[("destination", s("destination"))])
        );
        // An idea a maestro decided a proposal of, with none left pending, is one the maintainer deletes, at every sweep
        // while it stands (6.8; formula 1f point 6); a withdrawn draft decides nothing.
        // A proposal of before 1e is tied to its point's text by the same digest (F1F-8).
        let tied =
            || mine.iter().filter(|p| p.payload["idea"] == r["idea"] || p.payload["point"]["digest"] == r["idea"]);
        if tied().any(|p| matches!(p.state, "incorporated" | "discarded")) && tied().all(|p| p.state != "pending") {
            out += &format!("{}\n\n", t("delete", &[]));
        }
    }
    if !waiting.is_empty() {
        out += &format!("### {}\n\n", t("proposals", &[]));
    }
    // Each proposal in prose (formula 1c point 4): what it changes, what approving it does, and the two short commands
    // that decide it, each of which asks for the maestro's words; the identifier is only in them. Whether the idea it
    // answers still stands in the fermento does not matter (formula 1e point 4).
    for &p in &waiting {
        let target = p.payload["target"].as_str().unwrap_or_default();
        let moved = moved(record, p);
        let title = t(
            if moved { "proposal.stale" } else { "proposal.pending" },
            &[("idea", &about(record, alias, p)), ("target", &t(&format!("target.{target}"), &[]))],
        );
        out += &format!("**{title}**\n\n{}\n\n", t("changes", &[]));
        for u in p.payload["units"].as_array().into_iter().flatten() {
            let (kind, num) = (u["kind"].as_str().unwrap_or_default(), |k: &str| u[k].to_string());
            // A skill's files by their paths; an extension's assessment after it (formula 1g point 2).
            let files: Vec<&str> =
                u["files"].as_array().into_iter().flatten().filter_map(|f| f["path"].as_str()).collect();
            // A declaration by its table, `profiles.build` and the like (formula 1h point 2).
            let name = match kind {
                "declaration" => one_line(&crate::globals::table(u)),
                _ => one_line(u["name"].as_str().unwrap_or_default()),
            };
            let params = [("n", num("n")), ("m", num("m")), ("name", name), ("files", files.join(", "))];
            let params: Vec<(&str, &str)> = params.iter().map(|(k, v)| (*k, v.as_str())).collect();
            match (u["text"].as_str(), kind) {
                (_, "skill" | "agent") if !files.is_empty() => {
                    out += &format!("{}\n\n", t(&format!("unit.{kind}"), &params))
                }
                (Some(text), _) => {
                    out += &format!("{}\n\n{f}\n{text}\n{f}\n\n", t(&format!("unit.{kind}"), &params), f = fence(text));
                }
                (None, _) => out += &format!("{}\n\n", t(&format!("unit.{kind}-removed"), &params)),
            }
            if let Some(a) = u.get("assessment") {
                let a = |k: &str| one_line(a[k].as_str().unwrap_or_default());
                let keys = ["permissions", "provenance", "version", "effects"].map(|k| (k, a(k)));
                out += &format!("{}\n\n", t("assessment", &keys.each_ref().map(|(k, v)| (*k, v.as_str()))));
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
        out += &match moved {
            false => format!(
                "{} {}\n\n    fabrewk approve {id}\n    fabrewk discard {id}\n\n",
                t(&format!("effect.{target}"), &[]),
                t("decide", &[]),
                id = p.id
            ),
            true => format!("{}\n\n    fabrewk discard {}\n\n", t(&format!("moved.{target}"), &[]), p.id),
        };
    }
    out
}

/// The skills the tools load from outside the project (REQ-FER-10; formula 1e point 5), as [`skills`] gives them, in
/// `lang`: a check of the machine that `check` and `status` show, never part of the plan.
pub fn skills_text(lang: &str, skills: &Value) -> String {
    let t = |key: &str, params: &[(&str, &str)]| say(lang, &format!("fermento.{key}"), params);
    let mut out = format!("{}\n", t("skills", &[]));
    for s in skills.as_array().into_iter().flatten() {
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

/// Whether a directory at the domain's top, by its name, is a maintainer's: an alias, not a reserved name.
pub(crate) fn maintainer(name: &str) -> bool {
    crate::settings::is_alias(name) && !crate::settings::RESERVED.contains(&name)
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

/// A fermento read and split: its text and where its parts begin and end. Where there is none, as in a clone, since
/// the fermento never reaches a remote (formula 1e point 2), it is a new one in `lang`, whose input is empty.
pub fn open(domain: &Path, alias: &str, lang: &str) -> Result<(String, Parts), Error> {
    let path = domain.join(alias).join("fermento.md");
    // A new one is written where the maintainer's directory is, which must be one of the domain's, reached by no link
    // (F1E-2).
    let dir = std::fs::symlink_metadata(domain.join(alias)).map_or(true, |m| m.is_dir());
    let text = match std::fs::symlink_metadata(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && dir && crate::code::unlinked(domain, alias) => {
            empty(lang, &say(lang, "install.fermento", &[("alias", alias)]))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(refuse(
                Code::FermentoMissing,
                Some(&path),
                "the maintainer's directory is a link or no directory",
            ));
        }
        _ => read(domain, alias)?,
    };
    let parts = split(&text, alias).map_err(|(code, why)| refuse(code, Some(&path), why))?;
    Ok((text, parts))
}

/// The digest of a fermento's input: everything above the separator's block.
pub fn input_digest(text: &str, parts: &Parts) -> String {
    sha256_hex(&text.as_bytes()[..parts.input_end])
}

/// The fermento as it stands, split, once its input still has the digest `digest`; `INPUT_CHANGED` otherwise.
pub fn current(domain: &Path, alias: &str, digest: &str, lang: &str) -> Result<(String, Parts), Error> {
    let (text, parts) = open(domain, alias, lang)?;
    if input_digest(&text, &parts) != digest {
        let path = domain.join(alias).join("fermento.md");
        return Err(refuse(Code::InputChanged, Some(&path), "the input changed while the command ran"));
    }
    Ok((text, parts))
}

/// The fermento with its answer replaced by `answer` and its input as it was (REQ-FER-3); `INPUT_CHANGED` when the
/// input's digest is no longer `digest`. A fermento of an old form is converted (formulas 1c point 3, 1e point 1):
/// the Maestro heading in place of the line `MAESTRO:`, or above an input that had none, and the Agent heading in
/// place of the line `AGENT:` or of the separator's block, as `lang` renders them, the input kept byte for byte. What
/// is written is split again first: its maintainer's part must be the input as it stood.
pub fn compose(domain: &Path, alias: &str, digest: &str, lang: &str, answer: &str) -> Result<Vec<u8>, Error> {
    let (text, parts) = current(domain, alias, digest, lang)?;
    let why = "the answer would not leave the maintainer's part as it stands under the Maestro heading";
    let path = domain.join(alias).join("fermento.md");
    composed(&text, &parts, alias, lang, answer)
        .map(String::into_bytes)
        .ok_or_else(|| refuse(Code::SeparatorDamaged, Some(&path), why))
}

/// The text [`compose`] writes for `text`, split as `parts`, and `answer`; `None` when it would not split in the new
/// form with the same maintainer's part. A sweep composes it before writing anything (F1C-4).
pub fn composed(text: &str, parts: &Parts, alias: &str, lang: &str, answer: &str) -> Option<String> {
    let (maestro, agent, input) = (line(lang, "maestro"), line(lang, "agent"), parts.input(text));
    let head = match parts.form {
        Form::Headings => text[..parts.after].to_owned(),
        Form::Lines => format!("{}{maestro}\n{input}{agent}\n", &text[..parts.head]),
        Form::Marker => format!("{maestro}\n{input}{agent}\n"),
    };
    let out = format!("{head}{}\n{answer}", if head.ends_with('\n') { "" } else { "\n" });
    split(&out, alias).ok().filter(|p| p.form == Form::Headings && p.input(&out) == input).map(|_| out)
}

/// Whether a text leaves a fenced code block open, which would hold whatever the answer writes after it.
fn unclosed(text: &str) -> bool {
    let mut all: Vec<&str> = text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)).collect();
    all.push("");
    fenced(&all).last() == Some(&true)
}

/// A sweep's payload from what it saw (REQ-FER-3; formula 1e points 3 and 5).
pub fn sweep_payload(input: &str, ideas: &Value, heads: Value) -> Value {
    json!({"input": input, "ideas": ideas, "heads": heads})
}

/// The skills the tools load from outside the project, as this process's home gives them (REQ-FER-10).
pub fn installed(modules: &[Program], domain: &Path) -> Value {
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
    skills(modules, home.as_deref(), domain)
}
