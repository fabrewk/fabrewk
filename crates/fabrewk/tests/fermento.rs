//! Part 8a through the built binary (core-specification 12: REQ-FER-1 to REQ-FER-4, REQ-FER-8 to REQ-FER-10; PD-41's
//! sweep half; C6 and C12): `sweep` and `discard`, and every refusal they and `check` give, each asserting that
//! nothing was written (11.2 rule 4).

mod common;

use common::*;
use fabrewk_core::fermento::{self, Point};
use fabrewk_core::record::{Draft, Session, sha256_hex, subject_digest};
use serde_json::{Value, json};
use std::fs;

const SAY: &str = "Lo descarto: ya no hace falta.";
const H: &str = "0000000000000000000000000000000000000000000000000000000000000000";

fn published(name: &str) -> Fx {
    Fx::new(name, "published")
}

fn ok(ran: &Ran) {
    assert_eq!(ran.status, 0, "{ran:?}");
    if !ran.stdout.starts_with('{') {
        whole(&ran.all());
    }
}

fn fermento_path(fx: &Fx) -> std::path::PathBuf {
    fx.domain.join("xel/fermento.md")
}

fn text(fx: &Fx) -> String {
    fs::read_to_string(fermento_path(fx)).unwrap()
}

/// The points of the fermento as it stands.
fn points(fx: &Fx) -> Vec<Point> {
    points_of(fx, "xel")
}

fn points_of(fx: &Fx, alias: &str) -> Vec<Point> {
    let (text, parts) = fermento::open(&fx.domain, alias).unwrap();
    fermento::points(parts.input(&text))
}

fn edit(text: &str) -> Value {
    json!({"target": "alambique", "base": H, "keys": [], "result": H,
           "units": [{"kind": "point", "n": 6, "m": 1, "text": text}]})
}

/// The answer for every point of the fermento as it stands, with `edits` by point number; written outside the
/// domain as `answer.json`.
fn answer(fx: &Fx, edits: &[(u32, Value)]) -> &'static str {
    answer_of(fx, "xel", edits)
}

fn answer_of(fx: &Fx, alias: &str, edits: &[(u32, Value)]) -> &'static str {
    let rows: Vec<Value> = points_of(fx, alias)
        .iter()
        .map(|p| {
            let rec = json!({"point": format!("About {}", p.number), "clarify": "Say it in one line.", "destination": "alambique 6.1"});
            let mut row = json!({"number": p.number, "digest": p.digest, "recommendation": rec});
            if let Some((_, e)) = edits.iter().find(|(n, _)| *n == p.number) {
                row["edit"] = e.clone();
            }
            row
        })
        .collect();
    let doc = json!({"agent": {"tool": "claude-code", "provider": "anthropic", "model": "claude-sonnet-5-5"}, "points": rows});
    fs::write(fx.root.join("answer.json"), serde_json::to_vec(&doc).unwrap()).unwrap();
    "answer.json"
}

fn sweep(fx: &Fx, file: &str) -> Ran {
    fx.run(&["sweep", "xel", "--answer", file, "--json"])
}

fn log(fx: &Fx) -> usize {
    fx.git(&["rev-list", "--count", "HEAD"]).parse().unwrap()
}

#[test]
fn req_fer_3_a_valid_answer_records_the_events_and_changes_only_the_text_below_the_separator() {
    let fx = published("sweep");
    // A person's staged and unstaged edits of another file stay as they were (PD-41, the sweep half).
    fs::write(fx.root.join("README.md"), "staged\n").unwrap();
    fx.git(&["add", "README.md"]);
    fs::write(fx.root.join("README.md"), "unstaged\n").unwrap();
    let before = text(&fx);
    let (input_before, commits) = {
        let (t, p) = fermento::open(&fx.domain, "xel").unwrap();
        (fermento::input_digest(&t, &p), log(&fx))
    };
    let file = answer(&fx, &[(2, edit("**6.1.** New text."))]);
    let ran = sweep(&fx, file);
    ok(&ran);
    let doc = ran.doc();
    assert_eq!(
        (doc["schema"].as_str(), doc["points"].as_u64(), doc["proposals"].as_array().unwrap().len()),
        (Some("fabrewk.swept/2"), Some(2), 1)
    );
    // The events: the sweep, then the proposal, by the agent the answer names; the heads the sweep saw.
    let events = fx.events("fermento-xel");
    let kinds: Vec<&str> = events.iter().map(|e| e["kind"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["sweep-recorded", "proposal-recorded"]);
    assert_eq!(
        events[0]["actor"],
        json!({"kind": "agent", "tool": "claude-code", "provider": "anthropic", "modelRequested": "claude-sonnet-5-5", "modelObserved": null})
    );
    assert_eq!(events[0]["payload"]["input"], json!(input_before));
    // Claude Code's skills folder (part 9c) and Codex's two (part 9d) are listed: the fixture's home holds none.
    let none = |tool: &str| json!({"tool": tool, "listed": true, "names": [], "shadows": []});
    assert_eq!(events[0]["payload"]["skills"], json!([none("claude"), none("codex")]));
    assert_eq!(events[1]["payload"]["id"], doc["proposals"][0]);
    assert!(events.iter().all(|e| e.get("say").is_none()));
    // Only the text below the separator changed: the input's digest is the same, and the answer is in the
    // maintainer's language and equals one generated from the events.
    let after = text(&fx);
    let (t, p) = fermento::open(&fx.domain, "xel").unwrap();
    assert_eq!(fermento::input_digest(&t, &p), input_before);
    assert!(after.starts_with(&before[..before.len()]) && after.len() > before.len());
    let record = fabrewk_core::record::replay(&fx.domain, &fabrewk_core::identity::PolicyVerifier).unwrap();
    assert_eq!(&after[p.after..], format!("\n{}", fermento::answer(&record, "xel", "es")));
    assert!(after[p.after..].starts_with("\n## Respuesta del integrador\n\n**1. About 1**\n"), "{after}");
    // One record commit holds the events and the fermento, and nothing of the person's.
    assert_eq!(log(&fx), commits + 1);
    assert_eq!(fx.git(&["log", "-1", "--format=%s"]), "fabrewk: record");
    let files = fx.git(&["show", "--name-only", "--format=", "HEAD"]);
    assert!(
        files.contains(".brewstillery/xel/fermento.md") && files.contains("data/events/fermento-xel/000002-"),
        "{files}"
    );
    assert!(!files.contains("README.md") && !files.contains("answer.json"), "{files}");
    assert_eq!(fx.git(&["diff", "--cached", "--name-only"]), "README.md");
    assert_eq!(fs::read_to_string(fx.root.join("README.md")).unwrap(), "unstaged\n");
    assert_eq!(fx.git(&["status", "--porcelain", "--", ".brewstillery"]), "");
    // The check passes, and a sweep of the same answer records the sweep and no second proposal.
    ok(&fx.run(&["check"]));
    ok(&sweep(&fx, file));
    let kinds: Vec<String> = fx.events("fermento-xel").iter().map(|e| e["kind"].as_str().unwrap().to_owned()).collect();
    assert_eq!(kinds, ["sweep-recorded", "proposal-recorded", "sweep-recorded"]);
    assert_eq!(text(&fx), after);
}

#[test]
fn req_fer_3_where_the_mode_does_not_commit_the_input_need_not_be_committed() {
    let fx = Fx::new("sweep-unpublished", "unpublished");
    fs::write(fermento_path(&fx), text(&fx).replacen("First point.", "First point, edited.", 1)).unwrap();
    let ran = fx.run(&["sweep", "xel", "--answer", answer(&fx, &[]), "--json"]);
    ok(&ran);
    assert!(ran.doc()["commit"].is_null());
    assert!(text(&fx).contains("## Respuesta del integrador") && text(&fx).contains("First point, edited."));
}

#[test]
fn req_fer_3_points_that_are_gone_withdraw_their_open_proposals() {
    let fx = published("withdrawn");
    let doc = sweep(&fx, answer(&fx, &[(1, edit("**6.1.** One.")), (2, edit("**6.2.** Two."))])).doc();
    let ids: Vec<String> =
        doc["proposals"].as_array().unwrap().iter().map(|i| i.as_str().unwrap().to_owned()).collect();
    assert_eq!(ids.len(), 2);
    // The second point goes; the first is reworded (its proposal is stale, not withdrawn).
    fs::write(
        fermento_path(&fx),
        text(&fx).replace("2. Second point,\n   on two lines.\n\n", "").replace("First point.", "First, reworded."),
    )
    .unwrap();
    fx.commit("input");
    let ran = sweep(&fx, answer(&fx, &[]));
    ok(&ran);
    let doc = ran.doc();
    assert_eq!(doc["withdrawn"].as_array().unwrap().len(), 1);
    let events = fx.events("fermento-xel");
    let last = events.last().unwrap();
    assert_eq!((last["kind"].as_str(), last["actor"]["kind"].as_str()), (Some("proposal-withdrawn"), Some("fabrewk")));
    assert_eq!(last["payload"], json!({"id": doc["withdrawn"][0], "why": "point-gone"}));
    let answer_zone = text(&fx);
    assert!(answer_zone.contains("obsoleta"), "{answer_zone}");
    assert!(!answer_zone.contains(doc["withdrawn"][0].as_str().unwrap()));
    // A pending proposal of the first point remains, and the third sweep adds none.
    assert_eq!(answer_zone.matches("fabrewk discard").count(), 1);
}

#[test]
fn req_fer_8_a_state_typed_into_the_answer_is_overwritten_at_the_next_sweep() {
    let fx = published("typed");
    ok(&sweep(&fx, answer(&fx, &[(2, edit("**6.1.** New."))])));
    let generated = text(&fx);
    let typed = generated.replace("Lo que cambia:", "Incorporada.\n\nLo que cambia:");
    assert_ne!(typed, generated);
    fs::write(fermento_path(&fx), &typed).unwrap();
    fx.commit("typed by hand");
    ok(&sweep(&fx, answer(&fx, &[(2, edit("**6.1.** New."))])));
    assert_eq!(text(&fx), generated);
}

#[test]
fn req_fer_9_uncited_files_of_a_maintainers_space_are_never_read() {
    use std::os::unix::fs::PermissionsExt;
    let fx = published("uncited");
    let secret = fx.domain.join("xel/notes.txt");
    fs::write(&secret, "private notes\n").unwrap();
    fs::set_permissions(&secret, fs::Permissions::from_mode(0o000)).unwrap();
    ok(&fx.run(&["check"]));
    ok(&sweep(&fx, answer(&fx, &[])));
    ok(&fx.run(&["check"]));
    assert!(!text(&fx).contains("private notes"));
    fs::set_permissions(&secret, fs::Permissions::from_mode(0o644)).unwrap();
}

#[test]
fn refusal_answer_invalid() {
    let fx = published("invalid");
    let good = answer(&fx, &[]);
    let doc: Value = serde_json::from_str(&fs::read_to_string(fx.root.join(good)).unwrap()).unwrap();
    let write = |v: &Value| fs::write(fx.root.join("bad.json"), serde_json::to_vec(v).unwrap()).unwrap();
    let args = ["sweep", "xel", "--answer", "bad.json"];
    // Not there, not JSON, a directory, a file of a domain.
    refused(&fx, &["sweep", "xel", "--answer", "none.json"], "ANSWER_INVALID", 1, "es");
    fs::write(fx.root.join("bad.json"), "{ not json").unwrap();
    refused(&fx, &args, "ANSWER_INVALID", 1, "es");
    refused(&fx, &["sweep", "xel", "--answer", ".brewstillery/settings.toml"], "ANSWER_INVALID", 1, "es");
    // A shape that is not the file's, a point twice, an edit with no unit, the marker as a line of a text.
    let mut bad = doc.clone();
    bad["points"] = json!("none");
    write(&bad);
    refused(&fx, &args, "ANSWER_INVALID", 1, "es");
    let mut bad = doc.clone();
    bad["points"][1] = bad["points"][0].clone();
    write(&bad);
    refused(&fx, &args, "ANSWER_INVALID", 1, "es");
    let mut bad = doc.clone();
    bad["points"][0]["edit"] = json!({"target": "alambique", "base": H, "keys": [], "result": H, "units": []});
    write(&bad);
    refused(&fx, &args, "ANSWER_INVALID", 1, "es");
    let mut bad = doc.clone();
    bad["points"][0]["recommendation"]["clarify"] = json!(format!("a\n{}\nb", fermento::MARKER));
    write(&bad);
    refused(&fx, &args, "ANSWER_INVALID", 1, "es");
    // A line that opens a part, in any catalogue's rendering, would make the next split ambiguous (formula 1c).
    // F1C-1: a carriage return that ends the text is no line's own, since the answer writes a break after it.
    for line in ["MAESTRO:", "AGENTE:", "AGENT:", "AGENTE:\r", "MAESTRO:\r", &format!("{}\r", fermento::MARKER)] {
        let mut bad = doc.clone();
        bad["points"][1]["recommendation"]["destination"] = json!(format!("alambique\n{line}"));
        write(&bad);
        let before = fx.snapshot();
        refused(&fx, &args, "ANSWER_INVALID", 1, "es");
        assert!(fx.snapshot() == before, "{line}");
    }
    // The same words inside a line are prose, not a part's line.
    let mut fine = doc.clone();
    fine["points"][0]["recommendation"]["clarify"] = json!("Write it under MAESTRO: as a point.");
    write(&fine);
    ok(&fx.run(&args));
    // Without `--answer`, a usage error.
    assert_eq!(fx.run(&["sweep", "xel"]).status, 2);
}

#[test]
fn refusal_point_changed() {
    let fx = published("point");
    let file = answer(&fx, &[]);
    let args = ["sweep", "xel", "--answer", file];
    let doc: Value = serde_json::from_str(&fs::read_to_string(fx.root.join(file)).unwrap()).unwrap();
    // A point the answer lacks, one the fermento lacks, a digest that differs.
    let write = |v: &Value| fs::write(fx.root.join(file), serde_json::to_vec(v).unwrap()).unwrap();
    let mut short = doc.clone();
    short["points"].as_array_mut().unwrap().pop();
    write(&short);
    let e = refused(&fx, &args, "POINT_CHANGED", 1, "es");
    assert!(e["detail"].as_str().unwrap().contains("point 2"), "{e}");
    let mut extra = doc.clone();
    extra["points"][1]["number"] = json!(7);
    write(&extra);
    let e = refused(&fx, &args, "POINT_CHANGED", 1, "es");
    assert!(e["detail"].as_str().unwrap().contains("point 7"), "{e}");
    write(&doc);
    fs::write(fermento_path(&fx), text(&fx).replace("First point.", "First point, changed.")).unwrap();
    fx.commit("changed");
    let e = refused(&fx, &args, "POINT_CHANGED", 1, "es");
    assert!(e["detail"].as_str().unwrap().contains("point 1 changed"), "{e}");
}

#[test]
fn refusal_separator_missing_ambiguous_and_damaged_write_nothing() {
    let fx = published("separator");
    let file = answer(&fx, &[]);
    let args = ["sweep", "xel", "--answer", file];
    let good = text(&fx);
    let block = fermento::block("en", "xel");
    let old = old_fermento(INPUT);
    let cases = [
        // The form of formula 1c: a line missing, both inside a fence, a line twice, the two in the wrong order, and
        // the old separator beside them.
        ("SEPARATOR_MISSING", good.replace("AGENTE:\n", "")),
        ("SEPARATOR_MISSING", good.replace("MAESTRO:\n", "MAESTRO: \n")),
        ("SEPARATOR_MISSING", format!("```\n{good}```\n")),
        ("SEPARATOR_AMBIGUOUS", format!("{good}\nAGENTE:\n")),
        ("SEPARATOR_AMBIGUOUS", format!("MAESTRO:\n{good}")),
        ("SEPARATOR_AMBIGUOUS", format!("{good}\n{block}")),
        ("SEPARATOR_DAMAGED", format!("AGENTE:\n{INPUT}MAESTRO:\n")),
        // The old form, until its first sweep: as before 1c.
        ("SEPARATOR_MISSING", old.replace(fermento::MARKER, "")),
        ("SEPARATOR_AMBIGUOUS", format!("{old}\n{block}")),
        ("SEPARATOR_DAMAGED", old.replace("INPUT", "input")),
    ];
    for (code, broken) in cases {
        fs::write(fermento_path(&fx), &broken).unwrap();
        refused(&fx, &args, code, 1, "es");
        // `check` finds the same, as C6.
        let e = refused(&fx, &["check"], code, 3, "es");
        assert_eq!(e["check"], "C6");
    }
}

#[test]
fn formula_1c_3_the_first_sweep_converts_the_old_separator_once_keeping_the_input_byte_for_byte() {
    let fx = published("convert");
    // A fermento as 0.2.0 wrote it, committed by its maintainer.
    fs::write(fermento_path(&fx), old_fermento(INPUT)).unwrap();
    fx.commit("the old form");
    let before = text(&fx);
    let (t, p) = fermento::open(&fx.domain, "xel").unwrap();
    assert!(p.old);
    let (input, points_before) = (t[..p.input_end].to_owned(), points(&fx));
    let commits = log(&fx);
    let ran = sweep(&fx, answer(&fx, &[(2, edit("**6.1.** New."))]));
    ok(&ran);
    // The new form: MAESTRO: above the input, kept byte for byte, and AGENTE: (xel's es-MX) in place of the block.
    let after = text(&fx);
    let (t, p) = fermento::open(&fx.domain, "xel").unwrap();
    assert!(!p.old);
    assert_eq!(p.input(&t), input);
    assert!(after.starts_with(&format!("MAESTRO:\n{input}AGENTE:\n\n## Respuesta del integrador\n")), "{after}");
    assert!(!after.contains(fermento::MARKER) && !after.contains("▼▼▼"), "{after}");
    // The points keep their digests, so the proposal recorded with the conversion waits approvable, not stale.
    assert_eq!(points(&fx), points_before);
    assert!(after.contains("fabrewk approve ") && !after.contains("obsoleta"), "{after}");
    // One record commit holds the converted fermento, and check passes.
    assert_eq!(log(&fx), commits + 1);
    assert!(fx.git(&["show", "--name-only", "--format=", "HEAD"]).contains(".brewstillery/xel/fermento.md"));
    ok(&fx.run(&["check"]));
    // Once: the next sweep leaves the parts as they are and writes the same answer.
    ok(&sweep(&fx, answer(&fx, &[(2, edit("**6.1.** New."))])));
    assert_eq!(text(&fx), after);
    assert_ne!(before, after);
}

#[test]
fn formula_1c_3_the_conversion_is_in_the_maintainers_language_and_stops_when_the_input_opens_a_part() {
    // A maintainer with no personal file speaks the default `en`: the agent's line is AGENT:.
    let fx = published("convert-en");
    fs::remove_file(fx.domain.join("xel/settings.toml")).unwrap();
    fs::write(fermento_path(&fx), old_fermento(INPUT)).unwrap();
    fx.commit("the old form, in en");
    ok(&sweep(&fx, answer(&fx, &[])));
    assert!(text(&fx).starts_with(&format!("MAESTRO:\n{INPUT}AGENT:\n\n## Integrator's answer\n")), "{}", text(&fx));
    // An input that holds a line opening a part, outside code blocks, would not convert into one split: the sweep
    // stops with nothing written. Inside a fence the same line is only an example.
    let fx = published("convert-ambiguous");
    fs::write(fermento_path(&fx), old_fermento(&format!("{INPUT}AGENTE:\n\n"))).unwrap();
    fx.commit("an input with the agent's line");
    let file = answer_unchecked(&fx);
    let before = fx.snapshot();
    refused(&fx, &["sweep", "xel", "--answer", file], "SEPARATOR_AMBIGUOUS", 1, "es");
    assert!(fx.snapshot() == before);
    let example = format!("{INPUT}```\nMAESTRO:\nAGENTE:\n```\n\n");
    fs::write(fermento_path(&fx), old_fermento(&example)).unwrap();
    fx.commit("the lines as an example");
    ok(&sweep(&fx, answer(&fx, &[])));
    let (t, p) = fermento::open(&fx.domain, "xel").unwrap();
    assert_eq!(p.input(&t), example);
}

/// A rules edit adding `R<n>` to the rules as they stand in `fx`'s record.
fn rules_edit(fx: &Fx, n: u64, text: &str) -> Value {
    let record = fabrewk_core::record::replay(&fx.domain, &fabrewk_core::identity::PolicyVerifier).unwrap();
    let rules = fabrewk_core::alambique::rules(&record);
    let units = vec![json!({"kind": "rule", "n": n, "text": text})];
    let result = fabrewk_core::alambique::apply_rules(&rules, &units).unwrap();
    json!({"target": "rules", "base": fabrewk_core::alambique::rules_digest(&rules), "units": units, "keys": [],
           "result": fabrewk_core::alambique::rules_digest(&result)})
}

#[test]
fn f1c_3_a_proposal_recorded_before_the_conversion_is_approved_after_it() {
    // F1C-3: the proposal is on record before the fermento has its old form, and approving it after the
    // conversion is the real move, not a command printed.
    let fx = published("convert-approve");
    let id =
        sweep(&fx, answer(&fx, &[(1, rules_edit(&fx, 1, "One."))])).doc()["proposals"][0].as_str().unwrap().to_owned();
    fs::write(fermento_path(&fx), old_fermento(INPUT)).unwrap();
    fx.commit("the old form, with a proposal waiting");
    ok(&sweep(&fx, answer(&fx, &[])));
    let (t, p) = fermento::open(&fx.domain, "xel").unwrap();
    assert!(!p.old && p.input(&t) == INPUT);
    assert!(t.contains(&format!("fabrewk approve {id}")), "{t}");
    ok(&fx.run(&["approve", &id, "--say", SAY, "--json"]));
    ok(&fx.run(&["check"]));
}

#[test]
fn f1c_2_a_proposal_whose_target_changed_is_shown_out_of_date_and_not_approvable() {
    let fx = published("moved-rules");
    let doc = sweep(&fx, answer(&fx, &[(1, rules_edit(&fx, 1, "One.")), (2, rules_edit(&fx, 2, "Two."))])).doc();
    let (one, two) = (doc["proposals"][0].as_str().unwrap(), doc["proposals"][1].as_str().unwrap());
    ok(&fx.run(&["approve", one, "--say", SAY, "--json"]));
    ok(&sweep(&fx, answer(&fx, &[])));
    let zone = text(&fx);
    assert!(!zone.contains(&format!("fabrewk approve {two}")), "{zone}");
    assert!(
        zone.contains(
            "**Punto 2: una propuesta para las reglas del proyecto, obsoleta**\n\nLo que cambia:\n\nLa regla R2, con \
             este texto:"
        ) && zone.contains(&format!(
            "Ya no se puede aprobar: las reglas del proyecto cambiaron desde que se redactó. Un maestro la descarta \
             con este comando, que le pide sus palabras; un barrido posterior puede redactarla de nuevo sobre las \
             reglas como están.\n\n    fabrewk discard {two}\n\n"
        )),
        "{zone}"
    );
    // The answer and approve agree: approving it is refused.
    refused(&fx, &["approve", two, "--say", SAY], "PROPOSAL_STALE", 1, "es");
}

#[test]
fn f1c_1_a_skill_name_that_breaks_lines_is_written_on_one_line() {
    // A folder of the tools' skills whose name holds line breaks: the answer writes it on one line, so the next split
    // finds the parts once; both forms, and nothing is refused after the events are written.
    for old in [true, false] {
        let fx = published(if old { "skill-name-old" } else { "skill-name" });
        if old {
            fs::write(fermento_path(&fx), old_fermento(INPUT)).unwrap();
            fx.commit("the old form");
        }
        fs::create_dir_all(fx.home.join(format!(".claude/skills/x\nAGENTE:\n{}\ny", fermento::MARKER))).unwrap();
        ok(&sweep(&fx, answer(&fx, &[])));
        let zone = text(&fx);
        assert!(zone.contains(&format!("- claude: x\\u{{a}}AGENTE:\\u{{a}}{}\\u{{a}}y\n", fermento::MARKER)), "{zone}");
        let (t, p) = fermento::open(&fx.domain, "xel").unwrap();
        assert!(!p.old && p.input(&t) == INPUT);
        ok(&fx.run(&["check"]));
    }
}

#[test]
fn f1c_4_an_answer_that_would_break_the_parts_with_an_old_proposal_is_refused_before_anything_is_written() {
    for old in [true, false] {
        let fx = published(if old { "legacy-old" } else { "legacy" });
        if old {
            fs::write(fermento_path(&fx), old_fermento(INPUT)).unwrap();
            fx.commit("the old form");
        }
        // A proposal recorded before 1c, valid then, whose drafted text holds the line MAESTRO:.
        let mut payload = rules_edit(&fx, 1, "A rule.\nMAESTRO:\nMore.");
        let one = points(&fx).into_iter().find(|p| p.number == 1).unwrap();
        payload["point"] = json!({"number": 1, "digest": one.digest});
        let id = format!("p-{}", &subject_digest(&json!({"fermento": "xel", "proposal": payload})).unwrap()[..8]);
        payload["id"] = json!(id);
        let policy = sha256_hex(fs::read_to_string(fx.domain.join("settings.toml")).unwrap().as_bytes());
        let actor = json!({"kind": "agent", "tool": "claude-code", "provider": "anthropic", "modelRequested": "m", "modelObserved": null});
        let d = Draft {
            kind: "proposal-recorded".into(),
            actor,
            policy,
            instance: "SHA256:fixture".into(),
            say: None,
            payload,
        };
        let mut s = Session::begin(&fx.domain, None, &fabrewk_core::identity::PolicyVerifier).unwrap();
        let head = s.head("fermento-xel").unwrap();
        s.append("fermento-xel", head.as_ref(), &d, None).unwrap();
        s.finish(&fabrewk_core::identity::PolicyVerifier, &[]).unwrap();
        // Its text is fenced in the answer, so a sweep writes the parts once.
        let file = answer(&fx, &[]);
        let doc: Value = serde_json::from_str(&fs::read_to_string(fx.root.join(file)).unwrap()).unwrap();
        ok(&sweep(&fx, file));
        assert!(text(&fx).contains("\nMAESTRO:\nMore.\n"), "{}", text(&fx));
        ok(&fx.run(&["check"]));
        // A recommendation that leaves a fence open would let the proposal's line out of its block: refused before
        // anything is written, and the fermento and the record are as they were.
        let mut bad = doc.clone();
        bad["points"][1]["recommendation"]["clarify"] = json!("```");
        fs::write(fx.root.join("bad.json"), serde_json::to_vec(&bad).unwrap()).unwrap();
        let before = fx.snapshot();
        refused(&fx, &["sweep", "xel", "--answer", "bad.json"], "ANSWER_INVALID", 1, "es");
        assert!(fx.snapshot() == before);
        // F1C-5: a fence mark that follows words on its line opens nothing, as the answer writes point and
        // destination; on a line of its own in either, it does.
        let mut inline = doc.clone();
        inline["points"][0]["recommendation"]["point"] = json!("~~~ fences in examples");
        inline["points"][1]["recommendation"]["destination"] = json!("``` the alambique");
        fs::write(fx.root.join("bad.json"), serde_json::to_vec(&inline).unwrap()).unwrap();
        ok(&fx.run(&["sweep", "xel", "--answer", "bad.json"]));
        assert!(text(&fx).contains("**1. ~~~ fences in examples**"), "{}", text(&fx));
        ok(&fx.run(&["check"]));
        for field in ["point", "destination"] {
            let mut open = doc.clone();
            open["points"][0]["recommendation"][field] = json!("Words\n```");
            fs::write(fx.root.join("bad.json"), serde_json::to_vec(&open).unwrap()).unwrap();
            let before = fx.snapshot();
            refused(&fx, &["sweep", "xel", "--answer", "bad.json"], "ANSWER_INVALID", 1, "es");
            assert!(fx.snapshot() == before, "{field}");
        }
        // A fence the recommendation closes is its own text.
        bad["points"][1]["recommendation"]["clarify"] = json!("For example:\n\n```\nMAESTRO: here\n```");
        fs::write(fx.root.join("bad.json"), serde_json::to_vec(&bad).unwrap()).unwrap();
        ok(&fx.run(&["sweep", "xel", "--answer", "bad.json"]));
        ok(&fx.run(&["check"]));
    }
}

/// An answer for the fixture's two points, written without splitting the fermento (which may not split).
fn answer_unchecked(fx: &Fx) -> &'static str {
    let rows: Vec<Value> = fermento::points(INPUT)
        .iter()
        .map(|p| {
            let rec = json!({"point": "About", "clarify": "Say it.", "destination": "alambique 6.1"});
            json!({"number": p.number, "digest": p.digest, "recommendation": rec})
        })
        .collect();
    let doc = json!({"agent": {"tool": "claude-code", "provider": "anthropic", "model": "m"}, "points": rows});
    fs::write(fx.root.join("answer.json"), serde_json::to_vec(&doc).unwrap()).unwrap();
    "answer.json"
}

#[test]
fn refusal_input_uncommitted_where_the_mode_commits() {
    let fx = published("uncommitted");
    fs::write(fermento_path(&fx), text(&fx).replacen("First point.", "First point, edited.", 1)).unwrap();
    let args = ["sweep", "xel", "--answer", answer(&fx, &[])];
    refused(&fx, &args, "INPUT_UNCOMMITTED", 1, "es");
    // A staged edit is no better than an unstaged one; a committed one passes.
    fx.git(&["add", ".brewstillery/xel/fermento.md"]);
    refused(&fx, &args, "INPUT_UNCOMMITTED", 1, "es");
    fx.commit("edited");
    ok(&fx.run(&args));
}

#[test]
fn refusal_maintainer_unlisted_fermento_missing_and_alias_invalid() {
    let fx = published("maintainer");
    let file = answer(&fx, &[]);
    refused(&fx, &["sweep", "ana", "--answer", file], "MAINTAINER_UNLISTED", 1, "es");
    refused(&fx, &["sweep", "Xel", "--answer", file], "ALIAS_INVALID", 1, "es");
    // A directory with no fermento: `check` finds it unlisted (C12), and a listed one without a fermento missing.
    fs::create_dir(fx.domain.join("ana")).unwrap();
    let e = refused(&fx, &["check"], "MAINTAINER_UNLISTED", 3, "es");
    assert_eq!(e["check"], "C12");
    fs::write(fx.domain.join("ana/fermento.md"), fermento("# Ana\n\n")).unwrap();
    let ran = fx.run(&["check"]);
    assert_eq!(ran.status, 3, "an unlisted directory stays a finding: {ran:?}");
}

#[test]
fn refusal_fermento_missing() {
    let fx = published("missing");
    let file = answer(&fx, &[]);
    fs::remove_file(fermento_path(&fx)).unwrap();
    refused(&fx, &["sweep", "xel", "--answer", file], "FERMENTO_MISSING", 1, "es");
    let e = refused(&fx, &["check"], "FERMENTO_MISSING", 3, "es");
    assert_eq!(e["check"], "C12");
    // A link or a directory in its place is no fermento, and is not followed.
    fs::create_dir(fermento_path(&fx)).unwrap();
    refused(&fx, &["sweep", "xel", "--answer", file], "FERMENTO_MISSING", 1, "es");
    fs::remove_dir(fermento_path(&fx)).unwrap();
    std::os::unix::fs::symlink("../ALAMBIQUE.md", fermento_path(&fx)).unwrap();
    refused(&fx, &["sweep", "xel", "--answer", file], "FERMENTO_MISSING", 1, "es");
}

#[test]
fn req_fer_5_discard_records_the_move_and_the_next_sweep_drops_the_proposal() {
    let fx = published("discard");
    let doc = sweep(&fx, answer(&fx, &[(2, edit("**6.1.** New."))])).doc();
    let id = doc["proposals"][0].as_str().unwrap().to_owned();
    let before = text(&fx);
    refused(&fx, &["discard", "p-00000000", "--say", SAY], "PROPOSAL_UNKNOWN", 1, "es");
    refused(&fx, &["discard", "nonsense", "--say", SAY], "PROPOSAL_UNKNOWN", 1, "es");
    refused(&fx, &["discard", &id], "WORDS_MISSING", 1, "es");
    refused(&fx, &["discard", &id, "--say", "Estoy de acuerdo."], "WORDS_COPIED", 1, "es");
    let ran = fx.run(&["discard", &id, "--say", SAY, "--json"]);
    ok(&ran);
    let events = fx.events("fermento-xel");
    let last = events.last().unwrap();
    assert_eq!(last["kind"], "proposal-discarded");
    assert_eq!((last["payload"].clone(), last["say"]["text"].as_str()), (json!({"id": id}), Some(SAY)));
    assert_eq!(last["actor"], json!({"kind": "person", "alias": "xel", "role": "maestro"}));
    // It rewrites nothing: the answer shows it gone at the next sweep.
    assert_eq!(text(&fx), before);
    refused(&fx, &["discard", &id, "--say", SAY], "MOVE_NOT_ALLOWED", 1, "es");
    ok(&sweep(&fx, answer(&fx, &[])));
    assert!(!text(&fx).contains(&id));
    ok(&fx.run(&["check"]));
}

#[test]
fn refusal_discard_by_a_stranger_or_inside_an_agent() {
    let fx = published("discard-refused");
    let id = sweep(&fx, answer(&fx, &[(2, edit("**6.1.** New."))])).doc()["proposals"][0].as_str().unwrap().to_owned();
    for marker in ["CLAUDECODE", "CODEX_SANDBOX"] {
        let before = fx.snapshot();
        let ran = fx.run_env(&["discard", &id, "--say", SAY], &[(marker, "1")]);
        assert_eq!((ran.status, fx.snapshot() == before), (1, true), "{marker}: {ran:?}");
        // Carried by the agent, it is signed by the SSH agent only, and none is reachable here (formula 1d point 2).
        assert!(ran.stderr.contains("SIGNATURE_UNCONFIRMED"), "{ran:?}");
    }
    fx.git(&["config", "user.signingkey", fx.keys.join("stranger.pub").to_str().unwrap()]);
    refused(&fx, &["discard", &id, "--say", SAY], "ROLE_FORBIDDEN", 1, "en");
}

#[test]
fn req_cli_1_sweep_and_discard_are_declared_with_their_formats() {
    let fx = published("help");
    let help = fx.run(&["sweep", "--help"]);
    ok(&help);
    for field in ["agent", "points", "recommendation", "clarify", "destination", "edit", "units", "result"] {
        assert!(help.stdout.contains(field), "sweep --help lacks {field}");
    }
    assert!(help.stdout.contains("--answer <file>") && help.stdout.contains("ANSWER_INVALID"));
    assert!(fx.run(&["discard", "--help"]).stdout.contains("PROPOSAL_UNKNOWN"));
    assert_eq!(fx.run(&["sweep", "--answer", "a.json"]).status, 2);
    assert_eq!(fx.run(&["discard"]).status, 2);
    let digest = sha256_hex(b"x");
    assert_eq!(digest.len(), 64);
}

#[test]
fn req_fer_3_a_decided_proposal_whose_point_is_gone_is_left_as_it_was() {
    let fx = published("decided-gone");
    let doc = sweep(&fx, answer(&fx, &[(2, edit("**6.1.** Two."))])).doc();
    let id = doc["proposals"][0].as_str().unwrap().to_owned();
    ok(&fx.run(&["discard", &id, "--say", SAY, "--json"]));
    fs::write(fermento_path(&fx), text(&fx).replace("2. Second point,\n   on two lines.\n\n", "")).unwrap();
    fx.commit("input");
    let ran = sweep(&fx, answer(&fx, &[]));
    ok(&ran);
    assert_eq!(ran.doc()["withdrawn"], json!([]));
    assert_eq!(fx.events("fermento-xel").last().unwrap()["kind"], "sweep-recorded");
}

#[test]
fn refusal_record_id_collision_for_an_identifier_another_proposal_holds() {
    // The record holds the identifier the sweep would make: for another edit in the same fermento, and for the very
    // same edit in another maintainer's (a hash collision across aliases is a collision, not a repeated sweep).
    for (name, stream, result) in
        [("collision", "fermento-xel", "1".repeat(64)), ("collision-alias", "fermento-ana", H.to_owned())]
    {
        let fx = published(name);
        let given = edit("**6.1.** Two.");
        let two = points(&fx).into_iter().find(|p| p.number == 2).unwrap();
        let payload = json!({"point": {"number": 2, "digest": two.digest}, "target": given["target"], "base": given["base"],
                             "units": given["units"], "keys": given["keys"], "result": given["result"]});
        let id = format!("p-{}", &subject_digest(&json!({"fermento": "xel", "proposal": payload})).unwrap()[..8]);
        let mut other = payload.clone();
        other["id"] = json!(id);
        other["result"] = json!(result);
        let policy = sha256_hex(fs::read_to_string(fx.domain.join("settings.toml")).unwrap().as_bytes());
        let agent = json!({"kind": "agent", "tool": "claude-code", "provider": "anthropic", "modelRequested": "m", "modelObserved": null});
        let d = Draft {
            kind: "proposal-recorded".into(),
            actor: agent,
            policy,
            instance: "SHA256:fixture".into(),
            say: None,
            payload: other,
        };
        let mut s = Session::begin(&fx.domain, None, &fabrewk_core::identity::PolicyVerifier).unwrap();
        s.append(stream, None, &d, None).unwrap();
        s.finish(&fabrewk_core::identity::PolicyVerifier, &[]).unwrap();
        let file = answer(&fx, &[(2, given)]);
        refused(&fx, &["sweep", "xel", "--answer", file], "RECORD_ID_COLLISION", 1, "es");
    }
}

#[test]
fn req_fer_1_a_directory_that_is_no_maintainers_is_no_finding_of_c6_or_c12() {
    let fx = published("not-maintainers");
    // One that cannot be an alias, and one a name the domain reserves for something else.
    for dir in ["Notes", "skills", "bootstrap"] {
        fs::create_dir_all(fx.domain.join(dir)).unwrap();
    }
    // C8 names them in its own way; C6 and C12 find nothing there.
    let ran = fx.run(&["check"]);
    for code in ["MAINTAINER_UNLISTED", "FERMENTO_MISSING", "SEPARATOR_MISSING"] {
        assert!(!ran.stdout.contains(code), "{code}: {ran:?}");
    }
}

#[test]
fn refusal_input_uncommitted_for_an_edit_staged_while_the_working_copy_is_as_committed() {
    let fx = published("staged-input");
    let original = text(&fx);
    fs::write(fermento_path(&fx), original.replace("First point.", "First, staged.")).unwrap();
    fx.git(&["add", ".brewstillery/xel/fermento.md"]);
    fs::write(fermento_path(&fx), &original).unwrap();
    let staged = fx.git(&["diff", "--cached"]);
    assert!(staged.contains("First, staged."));
    let file = answer(&fx, &[]);
    let before = log(&fx);
    let e = refused(&fx, &["sweep", "xel", "--answer", file], "INPUT_UNCOMMITTED", 1, "es");
    assert!(e["detail"].as_str().unwrap().contains("staged"), "{e}");
    // Nothing was written, and the person's staged edit stands as it was (REQ-REG-10, PD-41).
    assert_eq!((log(&fx), text(&fx)), (before, original));
    assert_eq!(fx.git(&["diff", "--cached"]), staged);
}

#[test]
fn req_fer_4_two_maintainers_with_the_same_edit_have_two_proposals() {
    let fx = published("two-maintainers");
    let ana = format!("\n[maintainers.ana]\nrole = \"contributor\"\nkey = \"{}\"\n", public(&fx.keys, "stranger"));
    fx.edit_policy(&format!("{}{ana}", fs::read_to_string(fx.domain.join("settings.toml")).unwrap()));
    ok(&fx.run(&["adopt", "--say", SAY, "--widen", "maintainers.ana"]));
    fs::create_dir(fx.domain.join("ana")).unwrap();
    fs::write(fx.domain.join("ana/fermento.md"), format!("{INPUT}{}", fermento::block("en", "ana"))).unwrap();
    fx.commit("ana's fermento");
    let mut ids = Vec::new();
    for alias in ["xel", "ana"] {
        let file = answer_of(&fx, alias, &[(2, edit("**6.1.** Same."))]);
        let ran = fx.run(&["sweep", alias, "--answer", file, "--json"]);
        ok(&ran);
        let id = ran.doc()["proposals"][0].as_str().unwrap().to_owned();
        let zone = fs::read_to_string(fx.domain.join(alias).join("fermento.md")).unwrap();
        assert!(zone.contains(&format!("fabrewk discard {id}")), "{alias}: {zone}");
        ids.push(id);
    }
    assert_ne!(ids[0], ids[1]);
}
