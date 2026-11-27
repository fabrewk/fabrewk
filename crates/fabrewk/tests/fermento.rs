//! Part 8a through the built binary (core-specification 12: REQ-FER-1, REQ-FER-3, REQ-FER-4, REQ-FER-8 to REQ-FER-10;
//! PD-41's sweep half; C6 and C12; formulas 1c and 1e): `sweep` and `discard`, and every refusal they and `check` give,
//! each asserting that nothing was written (11.2 rule 4).

mod common;

use common::*;
use fabrewk_core::fermento::{self, Form};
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

/// The numbered ideas of `alias`'s fermento as it stands.
fn ideas_of(fx: &Fx, alias: &str) -> Vec<Idea> {
    let (text, parts) = fermento::open(&fx.domain, alias, "es").unwrap();
    ideas_in(parts.input(&text))
}

fn edit(text: &str) -> Value {
    json!({"target": "alambique", "base": H, "keys": [], "result": H,
           "units": [{"kind": "point", "n": 6, "m": 1, "text": text}]})
}

/// The answer for every numbered idea of the fermento as it stands, with `edits` by number; written outside the
/// domain as `answer.json`.
fn answer(fx: &Fx, edits: &[(u32, Value)]) -> &'static str {
    answer_of(fx, "xel", edits)
}

fn answer_of(fx: &Fx, alias: &str, edits: &[(u32, Value)]) -> &'static str {
    let rows: Vec<Value> = ideas_of(fx, alias).iter().map(|p| row(p, edits)).collect();
    write_answer(fx, rows)
}

fn row(p: &Idea, edits: &[(u32, Value)]) -> Value {
    let rec = json!({"point": format!("About {}", p.number), "clarify": "Say it in one line.", "destination": "alambique 6.1"});
    let mut row = json!({"idea": p.text, "recommendation": rec});
    if let Some((_, e)) = edits.iter().find(|(n, _)| *n == p.number) {
        row["edit"] = e.clone();
    }
    row
}

fn write_answer(fx: &Fx, ideas: Vec<Value>) -> &'static str {
    let doc = json!({"agent": {"tool": "claude-code", "provider": "anthropic", "model": "claude-sonnet-5-5"}, "ideas": ideas});
    fs::write(fx.root.join("answer.json"), serde_json::to_vec(&doc).unwrap()).unwrap();
    "answer.json"
}

fn sweep(fx: &Fx, file: &str) -> Ran {
    fx.run(&["sweep", "xel", "--answer", file, "--json"])
}

fn log(fx: &Fx) -> usize {
    fx.git(&["rev-list", "--count", "HEAD"]).parse().unwrap()
}

/// The fixture as Fabrewk left it before formula 1e: the domain's ignore file of then, and `xel`'s fermento in `text`,
/// committed with the rest.
fn before_1e(fx: &Fx, text: &str) {
    fs::write(fx.domain.join(".gitignore"), "local/\n").unwrap();
    fs::write(fermento_path(fx), text).unwrap();
    fx.commit("as before 1e");
    assert!(fx.git(&["ls-files", "--", ".brewstillery/xel/fermento.md"]).contains("fermento.md"));
}

#[test]
fn req_fer_3_a_valid_answer_records_the_events_and_writes_only_below_the_agent_heading() {
    let fx = published("sweep");
    // A person's staged and unstaged edits of another file stay as they were (PD-41, the sweep half).
    fs::write(fx.root.join("README.md"), "staged\n").unwrap();
    fx.git(&["add", "README.md"]);
    fs::write(fx.root.join("README.md"), "unstaged\n").unwrap();
    let before = text(&fx);
    let (input_before, commits) = {
        let (t, p) = fermento::open(&fx.domain, "xel", "es").unwrap();
        (fermento::input_digest(&t, &p), log(&fx))
    };
    let file = answer(&fx, &[(2, edit("**6.1.** New text."))]);
    let ran = sweep(&fx, file);
    ok(&ran);
    let doc = ran.doc();
    assert_eq!(
        (doc["schema"].as_str(), doc["ideas"].as_u64(), doc["proposals"].as_array().unwrap().len()),
        (Some("fabrewk.swept/3"), Some(2), 1)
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
    // Formula 1e points 3 and 5: each idea by the digest of its text, never the text; no skill of the machine. The
    // proposal is tied to its idea's digest, not to a number.
    let second = "2. Second point,\n   on two lines.";
    assert_eq!(events[0]["payload"]["ideas"][1]["idea"], json!(sha256_hex(second.as_bytes())));
    assert!(events[0]["payload"].get("skills").is_none() && events[0]["payload"].get("points").is_none());
    assert_eq!(events[1]["payload"]["idea"], json!(sha256_hex(second.as_bytes())));
    assert!(events[1]["payload"].get("point").is_none());
    assert!(!fx.git(&["log", "-p", "--all"]).contains("First point"));
    assert_eq!(events[1]["payload"]["id"], doc["proposals"][0]);
    assert!(events.iter().all(|e| e.get("say").is_none()));
    // Only the text below the Agent heading changed: the input's digest is the same, and the answer is in the
    // maintainer's language and equals one generated from the events.
    let after = text(&fx);
    let (t, p) = fermento::open(&fx.domain, "xel", "es").unwrap();
    assert_eq!(fermento::input_digest(&t, &p), input_before);
    assert!(after.starts_with(&before[..before.len()]) && after.len() > before.len());
    let record = fabrewk_core::record::replay(&fx.domain, &fabrewk_core::identity::PolicyVerifier).unwrap();
    assert_eq!(&after[p.after..], format!("\n{}", fermento::answer(&record, "xel", "es")));
    assert!(after[p.after..].starts_with("\n**1. About 1**\n"), "{after}");
    assert!(after.contains("**Una propuesta para el alambique, sobre: About 2**"), "{after}");
    // One record commit holds the events and not the fermento (formula 1e point 2), and nothing of the person's.
    assert_eq!(log(&fx), commits + 1);
    assert_eq!(fx.git(&["log", "-1", "--format=%s"]), "fabrewk: record");
    let files = fx.git(&["show", "--name-only", "--format=", "HEAD"]);
    assert!(!files.contains("fermento.md") && files.contains("data/events/fermento-xel/000002-"), "{files}");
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
fn formula_1e_2_a_sweep_reads_the_fermento_as_it_stands_and_writes_one_where_there_is_none() {
    // The input edited and never committed, in a mode that commits and in one that does not: no commit is asked.
    for mode in ["published", "unpublished"] {
        let fx = Fx::new(&format!("as-it-stands-{mode}"), mode);
        fs::write(fermento_path(&fx), text(&fx).replacen("First point.", "First point, edited.", 1)).unwrap();
        let ran = fx.run(&["sweep", "xel", "--answer", answer(&fx, &[]), "--json"]);
        ok(&ran);
        assert_eq!(ran.doc()["commit"].is_null(), mode == "unpublished", "{mode}");
        assert!(text(&fx).contains("**1. About 1**") && text(&fx).contains("First point, edited."), "{mode}");
    }
    // A clone has no fermento: the sweep writes a new one under the maintainer's headings, with the answer.
    let fx = published("no-fermento");
    fs::remove_file(fermento_path(&fx)).unwrap();
    ok(&fx.run(&["check"]));
    ok(&sweep(&fx, write_answer(&fx, vec![])));
    let written = text(&fx);
    let header = fabrewk_core::cli::say("es", "install.fermento", &[("alias", "xel")]);
    assert!(written.starts_with(&format!("{header}## Maestro [input]\n\n## Agente [output]\n\n")), "{written}");
    assert!(
        written.ends_with("Sin recomendaciones vigentes: no hay ideas que responder y nada espera a un maestro.\n")
    );
    assert_eq!(fx.git(&["status", "--porcelain", "--", ".brewstillery"]), "");
    ok(&fx.run(&["check"]));
}

#[test]
fn formula_1e_2_a_published_fixtures_remote_never_receives_a_fermentos_text() {
    let fx = published("remote");
    let remote = fx.root.parent().unwrap().join("remote.git");
    fx.program("git", &["init", "-q", "--bare", remote.to_str().unwrap()]);
    fx.git(&["remote", "add", "origin", remote.to_str().unwrap()]);
    // The maintainer writes, the integrator answers and drafts, the maestro approves: everything pushed.
    let idea = "Una idea sin número, que solo vive en esta copia.";
    fs::write(fermento_path(&fx), fermento(&format!("{INPUT}{idea}\n\n"))).unwrap();
    let mut rows: Vec<Value> = ideas_of(&fx, "xel").iter().map(|p| row(p, &[])).collect();
    let rec = json!({"point": "Una idea", "clarify": "Dila en una línea.", "destination": "las reglas"});
    rows.push(json!({"idea": idea, "recommendation": rec, "edit": rules_edit(&fx, 1, "One.")}));
    let id = sweep(&fx, write_answer(&fx, rows)).doc()["proposals"][0].as_str().unwrap().to_owned();
    ok(&fx.run(&["approve", &id, "--say", SAY]));
    fx.git(&["push", "-q", "origin", "main"]);
    // The remote holds no fermento, in no commit, and none of the maintainer's words nor the fermento's answer as
    // written there; the record keeps what was answered.
    let all = |args: &[&str]| fx.program("git", &[&["-C", remote.to_str().unwrap()][..], args].concat());
    assert!(!all(&["log", "--all", "--name-only", "--format="]).contains("fermento.md"));
    let history = all(&["log", "--all", "-p"]);
    for text in [idea, "First point", "Second point", "**1. About 1**", "Una propuesta para"] {
        assert!(!history.contains(text), "{text}");
    }
    assert!(history.contains("Dila en una línea."));
}

#[test]
fn formula_1e_2_a_fermento_a_commit_holds_leaves_the_tree_once_and_stays_on_disk() {
    let fx = published("untrack");
    before_1e(&fx, &lines_fermento(INPUT));
    let commits = log(&fx);
    ok(&sweep(&fx, answer(&fx, &[])));
    // The record commit takes the fermento out of the tree and the index, and converts the ignore file, which it
    // commits; the file stays on disk, in the form of 1e, its input as it was.
    assert_eq!(log(&fx), commits + 1);
    let files = fx.git(&["show", "--name-status", "--format=", "HEAD"]);
    assert!(
        files.contains("D\t.brewstillery/xel/fermento.md") && files.contains("M\t.brewstillery/.gitignore"),
        "{files}"
    );
    assert_eq!(fx.git(&["ls-files", "--", ".brewstillery/xel/fermento.md"]), "");
    assert_eq!(fs::read_to_string(fx.domain.join(".gitignore")).unwrap(), fabrewk_core::domain::GITIGNORE);
    let (t, p) = fermento::open(&fx.domain, "xel", "es").unwrap();
    assert!(p.form == Form::Headings && p.input(&t) == INPUT);
    assert_eq!(fx.git(&["status", "--porcelain", "--", ".brewstillery"]), "");
    ok(&fx.run(&["check"]));
    // Once: the next sweep commits its events alone.
    ok(&sweep(&fx, answer(&fx, &[])));
    let files = fx.git(&["show", "--name-only", "--format=", "HEAD"]);
    assert!(!files.contains("fermento.md") && !files.contains(".gitignore"), "{files}");
    // An ignore file the maintainers changed is not converted, and check reports it.
    let fx = published("untrack-own-ignore");
    before_1e(&fx, &fermento(INPUT));
    fs::write(fx.domain.join(".gitignore"), "local/\nnotes/\n").unwrap();
    fx.commit("their own ignore file");
    ok(&sweep(&fx, answer(&fx, &[])));
    assert_eq!(fs::read_to_string(fx.domain.join(".gitignore")).unwrap(), "local/\nnotes/\n");
    assert_eq!(fx.git(&["ls-files", "--", ".brewstillery/xel/fermento.md"]), "");
    let e = refused(&fx, &["check"], "GITIGNORE_CHANGED", 3, "es");
    assert_eq!(e["check"], "C8");
}

#[test]
fn formula_1e_3_ideas_numbered_or_not_are_answered_in_the_integrators_order() {
    let fx = published("ideas");
    let prose = "Una idea en prosa,\nsin número.";
    fs::write(fermento_path(&fx), fermento(&format!("{prose}\n\n1. Una numerada.\n\n"))).unwrap();
    let rec = |title: &str| json!({"point": title, "clarify": "Dila.", "destination": "el alambique"});
    let rows = vec![
        json!({"idea": "1. Una numerada.", "recommendation": rec("Primero la numerada")}),
        json!({"idea": prose, "recommendation": rec("Después la de prosa"), "edit": edit("**6.1.** Prosa.")}),
    ];
    let ran = sweep(&fx, write_answer(&fx, rows.clone()));
    ok(&ran);
    let zone = text(&fx);
    let (first, second) =
        (zone.find("**1. Primero la numerada**").unwrap(), zone.find("**2. Después la de prosa**").unwrap());
    assert!(first < second, "{zone}");
    assert!(zone.contains("**Una propuesta para el alambique, sobre: Después la de prosa**"), "{zone}");
    // An idea is a passage of the input as it stands, once: one that is not there, one that stands twice, a blank one.
    let file = fx.root.join("answer.json");
    for (idea, why) in [("Una idea que no está.", "idea 1"), ("Una", "idea 1"), (" ", "idea 1")] {
        let mut bad = rows.clone();
        bad[0]["idea"] = json!(idea);
        write_answer(&fx, bad);
        let before = fx.snapshot();
        let e = refused(&fx, &["sweep", "xel", "--answer", file.to_str().unwrap()], "POINT_CHANGED", 1, "es");
        assert!(e["detail"].as_str().unwrap().contains(why) && fx.snapshot() == before, "{idea:?}: {e}");
    }
}

#[test]
fn formula_1e_4_a_proposal_is_approved_after_its_idea_was_cleared_from_the_fermento() {
    let fx = published("cleared");
    let doc = sweep(&fx, answer(&fx, &[(1, rules_edit(&fx, 1, "One.")), (2, edit("**6.1.** Two."))])).doc();
    let (rules, other) =
        (doc["proposals"][0].as_str().unwrap().to_owned(), doc["proposals"][1].as_str().unwrap().to_owned());
    // The maintainer clears their part, and a sweep answers nothing: both proposals still wait, under their ideas.
    fs::write(fermento_path(&fx), fermento("\n")).unwrap();
    let ran = sweep(&fx, write_answer(&fx, vec![]));
    ok(&ran);
    assert_eq!(ran.doc()["withdrawn"], json!([]));
    let zone = text(&fx);
    for (id, about) in [(&rules, "About 1"), (&other, "About 2")] {
        assert!(zone.contains(&format!("fabrewk approve {id}")) && zone.contains(about), "{zone}");
    }
    ok(&fx.run(&["approve", &rules, "--say", SAY, "--json"]));
    // The integrator withdraws the other through its answer; a proposal no longer pending, or unknown, is refused.
    let mut doc: Value =
        serde_json::from_str(&fs::read_to_string(fx.root.join(write_answer(&fx, vec![]))).unwrap()).unwrap();
    doc["withdraw"] = json!([other]);
    fs::write(fx.root.join("withdraw.json"), serde_json::to_vec(&doc).unwrap()).unwrap();
    let ran = sweep(&fx, "withdraw.json");
    ok(&ran);
    assert_eq!(ran.doc()["withdrawn"], json!([other]));
    let last = fx.events("fermento-xel").pop().unwrap();
    assert_eq!(
        (last["kind"].as_str(), last["payload"].clone()),
        (Some("proposal-withdrawn"), json!({"id": other, "why": "answer"}))
    );
    assert!(!text(&fx).contains(&other));
    refused(&fx, &["sweep", "xel", "--answer", "withdraw.json"], "MOVE_NOT_ALLOWED", 1, "es");
    doc["withdraw"] = json!(["p-00000000"]);
    fs::write(fx.root.join("withdraw.json"), serde_json::to_vec(&doc).unwrap()).unwrap();
    refused(&fx, &["sweep", "xel", "--answer", "withdraw.json"], "PROPOSAL_UNKNOWN", 1, "es");
    doc["withdraw"] = json!([rules, rules]);
    fs::write(fx.root.join("withdraw.json"), serde_json::to_vec(&doc).unwrap()).unwrap();
    refused(&fx, &["sweep", "xel", "--answer", "withdraw.json"], "ANSWER_INVALID", 1, "es");
    ok(&fx.run(&["check"]));
}

#[test]
fn formula_1e_5_the_skills_outside_the_project_are_shown_by_check_and_status_and_never_answered() {
    let fx = published("outside-skills");
    fs::create_dir_all(fx.home.join(".claude/skills/verify-part")).unwrap();
    fs::create_dir_all(fx.home.join(".claude/skills/other")).unwrap();
    // The project's own skill, approved by a maestro (formula 1g point 2).
    let files = std::collections::BTreeMap::from([("SKILL.md".to_owned(), b"the method\n".to_vec())]);
    let assessment = json!({"permissions": "None.", "provenance": "Here.", "version": "1", "effects": "None."});
    let unit = json!({"kind": "skill", "name": "verify-part", "text": null, "assessment": assessment,
                      "files": [{"path": "SKILL.md", "text": "the method\n"}]});
    let empty = fabrewk_core::globals::digest(&Default::default());
    let edit = json!({"target": "extensions", "base": empty, "units": [unit], "keys": [],
                      "result": fabrewk_core::globals::digest(&files)});
    let doc = json!({"agent": {"tool": "claude-code", "provider": "anthropic", "model": "claude-opus-5-5"},
                     "asked": {"alias": "xel", "text": "Aprueba la skill.", "lang": "es-MX"}, "edit": edit});
    let file = fx.root.parent().unwrap().join("outside-skills.json");
    fs::write(&file, serde_json::to_vec(&doc).unwrap()).unwrap();
    let ran = fx.run(&["propose", file.to_str().unwrap(), "--json"]);
    let id = ran.doc()["id"].as_str().unwrap().to_owned();
    ok(&fx.run(&["approve", &id, "--say", "La apruebo."]));
    fx.commit("an approved skill");
    ok(&sweep(&fx, answer(&fx, &[])));
    let zone = text(&fx);
    assert!(!zone.contains("verify-part") && !zone.contains("Skills"), "{zone}");
    let shadow = "claude carga una skill llamada verify-part, que es también una skill aprobada de este proyecto.";
    let check = fx.run(&["check"]);
    ok(&check);
    assert!(check.stdout.contains("- claude: other, verify-part\n") && check.stdout.contains(shadow), "{check:?}");
    let doc = fx.run(&["check", "--json"]).doc();
    assert_eq!(
        doc["skills"][0],
        json!({"tool": "claude", "listed": true, "names": ["other", "verify-part"], "shadows": ["verify-part"]})
    );
    let status = fx.run(&["status"]);
    ok(&status);
    assert!(status.stdout.contains(shadow), "{status:?}");
    assert_eq!(fx.run(&["status", "--json"]).doc()["skills"], doc["skills"]);
    // No view holds them: what a machine loads is never part of the plan.
    assert!(!fs::read_to_string(fx.domain.join("STATUS.md")).unwrap().contains("verify-part"));
}

#[test]
fn req_fer_8_a_state_typed_into_the_answer_is_overwritten_at_the_next_sweep() {
    let fx = published("typed");
    ok(&sweep(&fx, answer(&fx, &[(2, edit("**6.1.** New."))])));
    let generated = text(&fx);
    let typed = generated.replace("Lo que cambia:", "Incorporada.\n\nLo que cambia:");
    assert_ne!(typed, generated);
    fs::write(fermento_path(&fx), &typed).unwrap();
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
    // A shape that is not the file's, the numbered points of before 1e, an idea twice, an edit with no unit, the
    // marker as a line of a text.
    let mut bad = doc.clone();
    bad["ideas"] = json!("none");
    write(&bad);
    refused(&fx, &args, "ANSWER_INVALID", 1, "es");
    let mut bad = doc.clone();
    bad["points"] = bad["ideas"].take();
    write(&bad);
    refused(&fx, &args, "ANSWER_INVALID", 1, "es");
    let mut bad = doc.clone();
    bad["ideas"][1] = bad["ideas"][0].clone();
    write(&bad);
    refused(&fx, &args, "ANSWER_INVALID", 1, "es");
    let mut bad = doc.clone();
    bad["ideas"][0]["edit"] = json!({"target": "alambique", "base": H, "keys": [], "result": H, "units": []});
    write(&bad);
    refused(&fx, &args, "ANSWER_INVALID", 1, "es");
    let mut bad = doc.clone();
    bad["ideas"][0]["recommendation"]["clarify"] = json!(format!("a\n{}\nb", fermento::MARKER));
    write(&bad);
    refused(&fx, &args, "ANSWER_INVALID", 1, "es");
    // What opens a part, in any form and catalogue, would make the next split ambiguous (formulas 1c and 1e). F1C-1:
    // a carriage return that ends the text is no line's own, since the answer writes a break after it.
    let marker = format!("{}\r", fermento::MARKER);
    let lines = [
        "## Maestro [input]",
        "## Agente [output]",
        "## Agent [output]",
        "## Agente [output]\r",
        "MAESTRO:",
        "AGENT:",
        &marker,
    ];
    for line in lines {
        let mut bad = doc.clone();
        bad["ideas"][1]["recommendation"]["destination"] = json!(format!("alambique\n{line}"));
        write(&bad);
        let before = fx.snapshot();
        refused(&fx, &args, "ANSWER_INVALID", 1, "es");
        assert!(fx.snapshot() == before, "{line}");
    }
    // The same words inside a line are prose, not a part's opener.
    let mut fine = doc.clone();
    fine["ideas"][0]["recommendation"]["clarify"] = json!("Write it under ## Maestro [input] as an idea.");
    write(&fine);
    ok(&fx.run(&args));
    // Without `--answer`, a usage error.
    assert_eq!(fx.run(&["sweep", "xel"]).status, 2);
}

#[test]
fn refusal_separator_missing_ambiguous_and_damaged_write_nothing() {
    let fx = published("separator");
    let file = answer(&fx, &[]);
    let args = ["sweep", "xel", "--answer", file];
    let good = text(&fx);
    let block = fermento::block("en", "xel");
    let (lines, old) = (lines_fermento(INPUT), old_fermento(INPUT));
    let cases = [
        // The form of formula 1e: a heading missing, both inside a fence, a heading twice, the two in the wrong order.
        ("SEPARATOR_MISSING", good.replace("## Agente [output]\n", "")),
        ("SEPARATOR_MISSING", good.replace("## Maestro [input]\n", "## Maestro [input] \n")),
        ("SEPARATOR_MISSING", format!("```\n{good}```\n")),
        ("SEPARATOR_AMBIGUOUS", format!("{good}\n## Agente [output]\n")),
        ("SEPARATOR_AMBIGUOUS", format!("## Maestro [input]\n{good}")),
        ("SEPARATOR_DAMAGED", format!("## Agente [output]\n{INPUT}## Maestro [input]\n")),
        // The form of 1c, until its first sweep: as in 1c.
        ("SEPARATOR_MISSING", lines.replace("AGENTE:\n", "")),
        ("SEPARATOR_AMBIGUOUS", format!("{lines}\nAGENTE:\n")),
        ("SEPARATOR_DAMAGED", format!("AGENTE:\n{INPUT}MAESTRO:\n")),
        // The form before 1c: as before it.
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
fn formula_1e_1_the_first_sweep_converts_each_old_form_once_keeping_the_input_byte_for_byte() {
    for (form, old) in [(Form::Lines, lines_fermento(INPUT)), (Form::Marker, old_fermento(INPUT))] {
        let fx = published(&format!("convert-{form:?}"));
        // A fermento as 1c, or 0.2.0, wrote it, committed by its maintainer then.
        before_1e(&fx, &old);
        let (t, p) = fermento::open(&fx.domain, "xel", "es").unwrap();
        assert_eq!(p.form, form);
        let input = p.input(&t).to_owned();
        let ran = sweep(&fx, answer(&fx, &[(2, edit("**6.1.** New."))]));
        ok(&ran);
        // The form of 1e: the Maestro heading above the input, kept byte for byte, and the Agent heading (xel's
        // es-MX) in place of the old opener or block.
        let after = text(&fx);
        let (t, p) = fermento::open(&fx.domain, "xel", "es").unwrap();
        assert_eq!((p.form, p.input(&t)), (Form::Headings, input.as_str()));
        assert!(
            after.starts_with(&format!("## Maestro [input]\n{input}## Agente [output]\n\n**1. About 1**\n")),
            "{after}"
        );
        assert!(!after.contains(fermento::MARKER) && !after.contains("▼▼▼") && !after.contains("MAESTRO:"), "{after}");
        assert!(after.contains("fabrewk approve ") && !after.contains("obsoleta"), "{after}");
        ok(&fx.run(&["check"]));
        // Once: the next sweep leaves the parts as they are and writes the same answer.
        ok(&sweep(&fx, answer(&fx, &[(2, edit("**6.1.** New."))])));
        assert_eq!(text(&fx), after);
    }
}

#[test]
fn formula_1e_1_the_conversion_is_in_the_maintainers_language_and_stops_when_the_input_opens_a_part() {
    // A maintainer with no personal file speaks the default `en`: the agent's heading is `## Agent [output]`.
    let fx = published("convert-en");
    fs::remove_file(fx.domain.join("xel/settings.toml")).unwrap();
    fs::write(fermento_path(&fx), lines_fermento(INPUT)).unwrap();
    ok(&sweep(&fx, answer(&fx, &[])));
    assert!(
        text(&fx).starts_with(&format!("## Maestro [input]\n{INPUT}## Agent [output]\n\n**1. About 1**")),
        "{}",
        text(&fx)
    );
    // An input that holds a heading of 1e, outside code blocks, is ambiguous (F1E-8): the sweep stops with nothing
    // written. Inside a fence the same heading is only an example.
    let fx = published("convert-ambiguous");
    fs::write(fermento_path(&fx), lines_fermento(&format!("{INPUT}## Agente [output]\n\n"))).unwrap();
    let rows: Vec<Value> = ideas_in(INPUT).iter().map(|p| row(p, &[])).collect();
    let file = write_answer(&fx, rows);
    let before = fx.snapshot();
    refused(&fx, &["sweep", "xel", "--answer", file], "SEPARATOR_AMBIGUOUS", 1, "es");
    assert!(fx.snapshot() == before);
    let example = format!("{INPUT}```\n## Maestro [input]\n## Agente [output]\n```\n\n");
    fs::write(fermento_path(&fx), lines_fermento(&example)).unwrap();
    ok(&sweep(&fx, answer(&fx, &[])));
    let (t, p) = fermento::open(&fx.domain, "xel", "es").unwrap();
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
    ok(&sweep(&fx, answer(&fx, &[])));
    let (t, p) = fermento::open(&fx.domain, "xel", "es").unwrap();
    assert!(p.form == Form::Headings && p.input(&t) == INPUT);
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
            "**Una propuesta para las reglas del proyecto, obsoleta, sobre: About 2**\n\nLo que cambia:\n\nLa regla \
             R2, con este texto:"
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
fn f1c_1_a_skill_name_that_breaks_lines_is_shown_on_one_line() {
    // A folder of the tools' skills whose name holds line breaks: `check` writes it on one line, and the fermento never
    // holds it, in either form (formula 1e point 5).
    for old in [true, false] {
        let fx = published(if old { "skill-name-old" } else { "skill-name" });
        if old {
            fs::write(fermento_path(&fx), old_fermento(INPUT)).unwrap();
        }
        fs::create_dir_all(fx.home.join(format!(".claude/skills/x\n## Agente [output]\n{}\ny", fermento::MARKER)))
            .unwrap();
        ok(&sweep(&fx, answer(&fx, &[])));
        let (t, p) = fermento::open(&fx.domain, "xel", "es").unwrap();
        assert!(p.form == Form::Headings && p.input(&t) == INPUT && !t.contains("- claude:"));
        // The name is written escaped, braces and all, so the output is checked without `whole`.
        let check = fx.run(&["check"]);
        assert_eq!(check.status, 0, "{check:?}");
        let line = format!("- claude: x\\u{{a}}## Agente [output]\\u{{a}}{}\\u{{a}}y\n", fermento::MARKER);
        assert!(check.stdout.contains(&line), "{check:?}");
    }
}

#[test]
fn f1c_4_an_answer_that_would_break_the_parts_with_an_old_proposal_is_refused_before_anything_is_written() {
    for old in [true, false] {
        let fx = published(if old { "legacy-old" } else { "legacy" });
        if old {
            fs::write(fermento_path(&fx), old_fermento(INPUT)).unwrap();
        }
        // A proposal recorded before the check of 1c held, whose drafted text holds the Maestro heading.
        let mut payload = rules_edit(&fx, 1, "A rule.\n## Maestro [input]\nMore.");
        let one = ideas_of(&fx, "xel").into_iter().find(|p| p.number == 1).unwrap();
        payload["idea"] = json!(sha256_hex(one.text.as_bytes()));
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
        assert!(text(&fx).contains("\n## Maestro [input]\nMore.\n"), "{}", text(&fx));
        ok(&fx.run(&["check"]));
        // A recommendation that leaves a fence open would let the proposal's line out of its block: refused before
        // anything is written, and the fermento and the record are as they were.
        let mut bad = doc.clone();
        bad["ideas"][1]["recommendation"]["clarify"] = json!("```");
        fs::write(fx.root.join("bad.json"), serde_json::to_vec(&bad).unwrap()).unwrap();
        let before = fx.snapshot();
        refused(&fx, &["sweep", "xel", "--answer", "bad.json"], "ANSWER_INVALID", 1, "es");
        assert!(fx.snapshot() == before);
        // F1C-5: a fence mark that follows words on its line opens nothing, as the answer writes point and
        // destination; on a line of its own in either, it does.
        let mut inline = doc.clone();
        inline["ideas"][0]["recommendation"]["point"] = json!("~~~ fences in examples");
        inline["ideas"][1]["recommendation"]["destination"] = json!("``` the alambique");
        fs::write(fx.root.join("bad.json"), serde_json::to_vec(&inline).unwrap()).unwrap();
        ok(&fx.run(&["sweep", "xel", "--answer", "bad.json"]));
        assert!(text(&fx).contains("**1. ~~~ fences in examples**"), "{}", text(&fx));
        ok(&fx.run(&["check"]));
        for field in ["point", "destination"] {
            let mut open = doc.clone();
            open["ideas"][0]["recommendation"][field] = json!("Words\n```");
            fs::write(fx.root.join("bad.json"), serde_json::to_vec(&open).unwrap()).unwrap();
            let before = fx.snapshot();
            refused(&fx, &["sweep", "xel", "--answer", "bad.json"], "ANSWER_INVALID", 1, "es");
            assert!(fx.snapshot() == before, "{field}");
        }
        // A fence the recommendation closes is its own text.
        bad["ideas"][1]["recommendation"]["clarify"] = json!("For example:\n\n```\n## Maestro [input] here\n```");
        fs::write(fx.root.join("bad.json"), serde_json::to_vec(&bad).unwrap()).unwrap();
        ok(&fx.run(&["sweep", "xel", "--answer", "bad.json"]));
        ok(&fx.run(&["check"]));
    }
}

#[test]
fn refusal_maintainer_unlisted_and_alias_invalid() {
    let fx = published("maintainer");
    let file = answer(&fx, &[]);
    refused(&fx, &["sweep", "ana", "--answer", file], "MAINTAINER_UNLISTED", 1, "es");
    refused(&fx, &["sweep", "Xel", "--answer", file], "ALIAS_INVALID", 1, "es");
    // A directory with no fermento: `check` finds it unlisted (C12).
    fs::create_dir(fx.domain.join("ana")).unwrap();
    let e = refused(&fx, &["check"], "MAINTAINER_UNLISTED", 3, "es");
    assert_eq!(e["check"], "C12");
    fs::write(fx.domain.join("ana/fermento.md"), fermento("# Ana\n\n")).unwrap();
    let ran = fx.run(&["check"]);
    assert_eq!(ran.status, 3, "an unlisted directory stays a finding: {ran:?}");
}

#[test]
fn refusal_fermento_missing_for_a_fermento_that_is_no_regular_file() {
    let fx = published("missing");
    let file = answer(&fx, &[]);
    // A link or a directory in its place is no fermento, and is not followed.
    fs::remove_file(fermento_path(&fx)).unwrap();
    fs::create_dir(fermento_path(&fx)).unwrap();
    refused(&fx, &["sweep", "xel", "--answer", file], "FERMENTO_MISSING", 1, "es");
    let e = refused(&fx, &["check"], "FERMENTO_MISSING", 3, "es");
    assert_eq!(e["check"], "C12");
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
    for field in
        ["agent", "ideas", "idea", "withdraw", "recommendation", "clarify", "destination", "edit", "units", "result"]
    {
        assert!(help.stdout.contains(field), "sweep --help lacks {field}");
    }
    assert!(!help.stdout.contains("number: ") && !help.stdout.contains("INPUT_UNCOMMITTED"), "{help:?}");
    assert!(help.stdout.contains("--answer <file>") && help.stdout.contains("ANSWER_INVALID"));
    assert!(fx.run(&["discard", "--help"]).stdout.contains("PROPOSAL_UNKNOWN"));
    assert_eq!(fx.run(&["sweep", "--answer", "a.json"]).status, 2);
    assert_eq!(fx.run(&["discard"]).status, 2);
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
        let two = ideas_of(&fx, "xel").into_iter().find(|p| p.number == 2).unwrap();
        let payload = json!({"idea": sha256_hex(two.text.as_bytes()), "target": given["target"], "base": given["base"],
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
fn req_fer_4_two_maintainers_with_the_same_edit_have_two_proposals() {
    let fx = published("two-maintainers");
    let ana = format!("\n[maintainers.ana]\nrole = \"contributor\"\nkey = \"{}\"\n", public(&fx.keys, "stranger"));
    fx.edit_policy(&format!("{}{ana}", fs::read_to_string(fx.domain.join("settings.toml")).unwrap()));
    ok(&fx.run(&["adopt", "--say", SAY, "--widen", "maintainers.ana"]));
    fs::create_dir(fx.domain.join("ana")).unwrap();
    fs::write(fx.domain.join("ana/fermento.md"), format!("{INPUT}{}", fermento::block("en", "ana"))).unwrap();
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

#[test]
fn f1e_1_the_installation_writes_the_fermento_and_commits_it_in_no_mode() {
    for mode in ["published", "own-repository"] {
        let fx = product(&format!("install-fermento-{mode}"));
        let key = fx.keys.join("ana.pub");
        let opts = ["--alias", "ana", "--key", key.to_str().unwrap(), "--publication", mode, "--tool", "claude"];
        let assess = fx.run(&[&["assess", "--json"][..], &opts].concat());
        assert_eq!(assess.status, 0, "{assess:?}");
        let digest = assess.doc()["digest"].as_str().unwrap().to_owned();
        let applied = fx.run(&[&["apply", digest.as_str()][..], &opts, &["--say", "Lo aplico.", "--json"]].concat());
        assert_eq!(applied.status, 0, "{applied:?}");
        let (root, rel) = match mode {
            "published" => (&fx.root, ".brewstillery/ana/fermento.md"),
            _ => (&fx.domain, "ana/fermento.md"),
        };
        assert!(fx.domain.join("ana/fermento.md").is_file(), "{mode}");
        let at = |args: &[&str]| fx.git(&[&["-C", root.to_str().unwrap()][..], args].concat());
        assert_eq!(at(&["ls-tree", "HEAD", "--", rel]), "", "{mode}");
        // The maintainer's own commit of everything does not take it either: the ignore file leaves it out.
        fs::write(fx.domain.join("ana/fermento.md"), fermento("PRIVATE-INPUT\n")).unwrap();
        at(&["add", "-A"]);
        at(&["commit", "-q", "--allow-empty", "-m", "ordinary work"]);
        assert!(!at(&["log", "-p", "--all"]).contains("PRIVATE-INPUT"), "{mode}");
    }
}

#[test]
fn f1e_2_a_maintainers_directory_reached_through_a_link_is_written_through_by_no_sweep() {
    let fx = published("linked-maintainer");
    let elsewhere = fx.root.parent().unwrap().join("elsewhere");
    fs::create_dir(&elsewhere).unwrap();
    fs::rename(fx.domain.join("xel"), fx.root.parent().unwrap().join("xel-saved")).unwrap();
    std::os::unix::fs::symlink(&elsewhere, fx.domain.join("xel")).unwrap();
    // The maintainer's own file went with the directory: they are spoken to in the default `en`.
    refused(&fx, &["sweep", "xel", "--answer", write_answer(&fx, vec![])], "FERMENTO_MISSING", 1, "en");
    assert!(!elsewhere.join("fermento.md").exists());
}

#[test]
fn f1e_3_an_idea_that_stands_twice_overlapping_is_not_once() {
    let fx = published("overlap");
    fs::write(fermento_path(&fx), fermento("go go go\n\nñañaña\n")).unwrap();
    let rec = json!({"point": "Title", "clarify": "Clarify.", "destination": "chat"});
    for idea in ["go go", "ñaña"] {
        let file = write_answer(&fx, vec![json!({"idea": idea, "recommendation": rec})]);
        refused(&fx, &["sweep", "xel", "--answer", file], "POINT_CHANGED", 1, "es");
    }
    ok(&sweep(&fx, write_answer(&fx, vec![json!({"idea": "go go go", "recommendation": rec})])));
}

#[test]
fn f1e_6_any_write_command_takes_a_fermento_a_commit_holds_out_of_the_tree() {
    let fx = published("untrack-any-command");
    let rel = ".brewstillery/xel/fermento.md";
    before_1e(&fx, &lines_fermento("Old private idea.\n"));
    fs::write(fermento_path(&fx), lines_fermento("NEW-PRIVATE-STAGED-IDEA\n")).unwrap();
    fx.git(&["add", rel]);
    // A write command that is no sweep: the record commit takes the fermento out, and converts the ignore file.
    fs::write(fx.domain.join("ALAMBIQUE.md"), "# The project\n").unwrap();
    ok(&fx.run(&["approve", "alambique", "--say", SAY, "--json"]));
    assert_eq!(
        (fx.git(&["ls-tree", "HEAD", "--", rel]), fx.git(&["ls-files", "--", rel])),
        (String::new(), String::new())
    );
    assert_eq!(fs::read_to_string(fx.domain.join(".gitignore")).unwrap(), fabrewk_core::domain::GITIGNORE);
    assert!(text(&fx).contains("NEW-PRIVATE-STAGED-IDEA"));
    fx.git(&["commit", "-q", "--allow-empty", "-m", "ordinary work"]);
    assert!(!fx.git(&["log", "-p", "--all"]).contains("NEW-PRIVATE-STAGED-IDEA"));
}

#[test]
fn f1e_7_a_document_named_fermento_outside_a_maintainers_directory_is_the_persons() {
    let fx = published("other-fermento");
    let rel = ".brewstillery/skills/fermento.md";
    fs::create_dir_all(fx.domain.join("skills")).unwrap();
    fs::write(fx.domain.join("skills/fermento.md"), "A reference.\n").unwrap();
    fx.git(&["add", "-f", rel]);
    fs::write(fx.domain.join("ALAMBIQUE.md"), "# The project\n").unwrap();
    ok(&fx.run(&["approve", "alambique", "--say", SAY, "--json"]));
    assert_eq!(fx.git(&["ls-files", "--", rel]), rel);
}

#[test]
fn f1e_9_an_idea_that_is_empty_or_no_text_is_refused_by_its_code() {
    let rec = json!({"point": "x", "clarify": "x", "destination": "chat"});
    for input in ["", "é\n"] {
        let fx = published(&format!("empty-idea-{}", input.len()));
        fs::write(fermento_path(&fx), fermento(input)).unwrap();
        let file = write_answer(&fx, vec![json!({"idea": "", "recommendation": rec})]);
        refused(&fx, &["sweep", "xel", "--answer", file], "POINT_CHANGED", 1, "es");
        for idea in [json!(null), json!(2), json!([]), json!({"a": "b"})] {
            let file = write_answer(&fx, vec![json!({"idea": idea, "recommendation": rec})]);
            refused(&fx, &["sweep", "xel", "--answer", file], "ANSWER_INVALID", 1, "es");
        }
    }
}

#[test]
fn f1e_10_the_ignore_file_of_before_1e_is_converted_in_every_mode() {
    let fx = Fx::new("unpublished-ignore", "unpublished");
    fs::write(fx.domain.join(".gitignore"), "local/\n").unwrap();
    fs::write(fermento_path(&fx), lines_fermento(INPUT)).unwrap();
    ok(&sweep(&fx, answer(&fx, &[])));
    assert_eq!(fs::read_to_string(fx.domain.join(".gitignore")).unwrap(), fabrewk_core::domain::GITIGNORE);
    ok(&fx.run(&["check"]));
}

#[test]
fn f1e_11_a_fermento_whose_directory_is_gone_leaves_the_tree_too() {
    let fx = published("gone-directory");
    let rel = ".brewstillery/xel/fermento.md";
    before_1e(&fx, &lines_fermento("Old private idea.\n"));
    fs::write(fermento_path(&fx), lines_fermento("NEW PRIVATE INPUT\n")).unwrap();
    fx.git(&["add", rel]);
    fs::remove_dir_all(fx.domain.join("xel")).unwrap();
    fs::write(fx.domain.join("ALAMBIQUE.md"), "# The project\n").unwrap();
    ok(&fx.run(&["approve", "alambique", "--say", SAY, "--json"]));
    assert_eq!(
        (fx.git(&["ls-tree", "HEAD", "--", rel]), fx.git(&["ls-files", "--", rel])),
        (String::new(), String::new())
    );
    fx.git(&["commit", "-q", "--allow-empty", "-m", "ordinary work"]);
    assert!(!fx.git(&["log", "-p", "--all"]).contains("NEW PRIVATE INPUT"));
}

#[test]
fn f1e_13_an_answer_that_is_no_object_is_refused_by_its_code() {
    let fx = published("answer-shape");
    for doc in ["1", "true", "\"a\"", "[]", "null"] {
        fs::write(fx.root.join("answer.json"), doc).unwrap();
        refused(&fx, &["sweep", "xel", "--answer", "answer.json"], "ANSWER_INVALID", 1, "es");
    }
}

/// F1D-7: in a fresh clone, which has no machine's area, a refused move leaves none: the lock's directory the command
/// made is removed, whatever refused it, the SSH agent's missing signature included.
#[test]
fn f1d_7_a_refusal_in_a_fresh_clone_leaves_no_machines_area() {
    let fx = published("fresh-clone-refusal");
    let id = sweep(&fx, answer(&fx, &[(2, edit("**6.1.** New."))])).doc()["proposals"][0].as_str().unwrap().to_owned();
    let local = fx.domain.join("local");
    fs::remove_dir_all(&local).unwrap();
    let ran = fx.run_env(&["discard", &id, "--say", SAY], &[("CLAUDECODE", "1")]);
    assert!(ran.status == 1 && ran.stderr.contains("SIGNATURE_UNCONFIRMED"), "{ran:?}");
    assert!(!local.exists());
    refused(&fx, &["discard", "p-00000000", "--say", SAY], "PROPOSAL_UNKNOWN", 1, "es");
    assert!(!local.exists());
    // A command that ends well keeps it, its lock and caches.
    ok(&fx.run(&["discard", &id, "--say", SAY]));
    assert!(local.join("lock").exists());
}
