//! The formula's subphase 1b through the built binary (FORMULA.md, "1b. Autonomy inside the approved formula"): a
//! phase's bounds, which Fabrewk checks (point 1); the whole task cycle made by an agent inside them, unsigned, without
//! words, each move citing the formula's approval and the cut in progress, with no person's move after the formula's
//! approval (points 2 and 4); each bound exceeded refused `BOUND_EXCEEDED`, naming it, with nothing written (point 3);
//! the person's moves that remain refused inside an agent, and asked for their words on a terminal (point 5); and the
//! base rules 1 and 7 that say so (point 6). These tests run real cells and need `bwrap`, `pasta` and the network.

mod common;

use common::flow::*;
use common::*;
use fabrewk_core::record::{Draft, Session, encode, sha256_hex};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::fs;

/// The environment of a process inside Claude Code, the integrator.
const AGENT: [(&str, &str); 1] = [("CLAUDECODE", "1")];

/// The bounds of the fixtures' first phase: their builder's and reviewer's profiles, their provider, `src/**`, and the
/// budget of F-1's stage, twelve dispatches and 240 minutes.
const BOUNDS: &str = "Bounds:\n\n- paths: `src/**`\n- dispatches: 12\n- minutes: 240\n- providers: `anthropic`\n\
                      - build: `build`\n- review: `review`\n";

/// A formula whose first phase declares `bounds` and holds the cut `1a`; its second declares wider ones, which are
/// never the first's.
fn formula(bounds: &str) -> String {
    format!(
        "# Formula\n\nHow it works.\n\n## Phase 1: the first\n\n{bounds}\n### 1a. The cut\n\n1. Do it.\n\n\
         ## Phase 2: the next\n\nBounds:\n\n- paths: `**`\n- dispatches: 99\n- minutes: 9999\n\n### 2a. Later\n\n1. Then.\n"
    )
}

fn ok(ran: &Ran) {
    assert_eq!(ran.status, 0, "{ran:?}");
}

/// Writes the formula with `bounds` and has `xel` approve it, a person's move.
fn approve(fx: &Fx, bounds: &str) {
    fs::write(fx.domain.join("FORMULA.md"), formula(bounds)).unwrap();
    ok(&fx.run(&["approve", "formula", "--say", "La apruebo.", "--json"]));
}

/// F-1's fixture with the formula approved and its cut `1a` opened by the integrator.
fn inside(name: &str, bounds: &str) -> Fx {
    let fx = fixture(name, "published");
    approve(&fx, bounds);
    ok(&fx.run_env(&["cut", "1a", "--json"], &AGENT));
    fx
}

/// The write command `args` run by the agent, which must succeed or wait (exit 4 when it waits); its document.
fn agent(fx: &Fx, args: &[&str]) -> Value {
    let ran = fx.run_env(&[args, &["--json"]].concat(), &AGENT);
    assert!([0, 4].contains(&ran.status), "{args:?}: {ran:?}");
    ran.doc()
}

/// A stage of one task, each merged into F-1's defaults (`src/**`, its profiles, twelve dispatches and 240 minutes),
/// proposed by the agent; gives the stage's and the task's identifiers.
fn proposed(fx: &Fx, stage: Value, task: Value) -> (String, String) {
    let head = fx.git(&["rev-parse", "HEAD"]);
    let mut s = json!({"lang": "en", "goal": "Build it.", "budget": {"dispatches": 12, "minutes": 240}, "checks": {}, "settings": {}});
    let mut t = json!({
        "lang": "en", "goal": "Make it.", "requirements": [{"text": "It builds.", "criterion": "it builds"}],
        "base": head, "dependencies": [], "allowed": ["src/**"], "profiles": {"build": "build", "review": "review"},
        "checks": [], "limits": {"rounds": 3, "dispatches": 6, "minutes": 120}, "delegationLanguage": "en",
        "settings": {},
    });
    for (into, from) in [(&mut s, &stage), (&mut t, &task)] {
        for (k, v) in from.as_object().unwrap() {
            into[k] = v.clone();
        }
    }
    let doc = agent(fx, &["propose", &outside(fx, "plan.json", &json!({"stage": s, "tasks": [t]}))]);
    (doc["stage"]["id"].as_str().unwrap().to_owned(), doc["tasks"][0]["id"].as_str().unwrap().to_owned())
}

/// The agent's refusal of `args` (see [`refused_env`]), whose detail starts with `bound`; gives the detail.
fn exceeds(fx: &Fx, args: &[&str], bound: &str) -> String {
    let e = refused_env(fx, args, &AGENT, "BOUND_EXCEEDED", 1, "es");
    let detail = e["detail"].as_str().unwrap().to_owned();
    assert!(detail.starts_with(bound), "{args:?}: {detail}");
    detail
}

fn strs(v: &[String]) -> Vec<&str> {
    v.iter().map(String::as_str).collect()
}

/// Who each decision `status` lists waits for, by its identifier.
fn waiting(fx: &Fx) -> Vec<(String, String)> {
    let doc = fx.run(&["status", "--json"]).doc();
    let all = doc["waiting"].as_array().unwrap().iter();
    all.map(|w| (w["id"].as_str().unwrap().to_owned(), w["who"].as_str().unwrap().to_owned())).collect()
}

// ---- Points 2 and 4: the whole cycle, with no person's move -----------------------------------------------------------

#[test]
#[cfg_attr(fabrewk_cell, ignore = "host: nested confinement")]
fn formula_1b_2_4_the_whole_task_cycle_inside_the_formula_takes_no_persons_move() {
    let fx = inside("f1b-cycle", BOUNDS);
    let approval = fx.events("formula").into_iter().rfind(|e| e["kind"] == "formula-approved").unwrap();
    let cites = json!({"seq": approval["seq"], "digest": sha256_hex(&encode(&approval).unwrap()), "cut": "1a"});
    let before: BTreeSet<String> = fx.git(&["ls-files", ".brewstillery/data"]).lines().map(str::to_owned).collect();
    // F-1's stage of two tasks, the second depending on the first, from its proposal to its close, by the agent.
    let doc = agent(&fx, &["propose", &plan(&fx)]);
    let stage = doc["stage"]["id"].as_str().unwrap().to_owned();
    let ids: Vec<String> =
        doc["tasks"].as_array().unwrap().iter().map(|t| t["id"].as_str().unwrap().to_owned()).collect();
    // While the cut is in progress, the stage waits for the integrator, not for a maestro.
    assert!(waiting(&fx).contains(&(stage.clone(), "integrator".into())), "{:?}", waiting(&fx));
    agent(&fx, &["authorize", &stage, "--seen", &shown(&fx, &stage)]);
    agent(&fx, &["run", &stage]);
    assert_eq!(kinds(&fx, &ids[0]).last().unwrap(), "task-verified");
    assert!(waiting(&fx).contains(&(ids[0].clone(), "integrator".into())), "{:?}", waiting(&fx));
    // Accepted by the agent once its checks passed and an independent review accepted the same candidate, and
    // integrated with no person's move.
    agent(&fx, &["accept", &ids[0], "--seen", &accepting(&fx, &ids[0])]);
    assert_eq!(kinds(&fx, &ids[0]).last().unwrap(), "task-integrated");
    agent(&fx, &["run", &stage]);
    agent(&fx, &["accept", &ids[1], "--seen", &accepting(&fx, &ids[1])]);
    assert_eq!(fs::read_to_string(fx.root.join("src/log.txt")).unwrap(), "x\nx\nx\n");
    agent(&fx, &["sweep", "xel", "--answer", &answer(&fx, "xel", &[])]);
    agent(&fx, &["close", &stage]);
    assert_eq!(fx.events(&format!("stage-{stage}")).last().unwrap()["kind"], "stage-closed");
    ok(&fx.run(&["check"]));
    // Since the formula's approval no event is a person's and no signature was written; each move a person made
    // before is the agent's, which cites the approval and the cut, and Fabrewk's own events follow.
    let after: Vec<String> = fx.git(&["ls-files", ".brewstillery/data"]).lines().map(str::to_owned).collect();
    let new: Vec<&String> = after.iter().filter(|f| !before.contains(*f)).collect();
    assert!(new.iter().all(|f| !f.ends_with(".sig")), "{new:?}");
    let delegated = ["stage-authorized", "run-started", "task-accepted", "stage-closed"];
    let mut moved = BTreeSet::new();
    for f in new {
        let e: Value = serde_json::from_slice(&fs::read(fx.root.join(f)).unwrap()).unwrap();
        let kind = e["kind"].as_str().unwrap();
        assert_ne!(e["actor"]["kind"], "person", "{f}");
        assert!(e.get("say").is_none(), "{f}");
        if delegated.contains(&kind) {
            let actor = json!({"kind": "agent", "tool": "claude-code", "provider": "anthropic", "modelRequested": null, "modelObserved": null});
            assert_eq!((&e["actor"], &e["payload"]["formula"]), (&actor, &cites), "{f}");
            moved.insert(kind.to_owned());
        }
    }
    assert_eq!(moved.len(), delegated.len(), "{moved:?}");
}

// ---- Point 3: each bound exceeded is refused ----------------------------------------------------------------------------

#[test]
fn formula_1b_1_3_each_bound_exceeded_is_refused_naming_it() {
    let fx = inside("f1b-bounds", BOUNDS);
    let (stage, task) = proposed(&fx, json!({}), json!({}));
    let authorize = |id: &str| vec!["authorize".to_owned(), id.to_owned(), "--seen".to_owned(), shown(&fx, id)];
    // Each bound of the phase, narrowed below what the stage takes in an approved edit of the formula: the move
    // waits for that edit, whatever else would allow it.
    for (bound, bounds) in [
        ("paths: src/** is not inside the phase's (docs/**)", BOUNDS.replace("src/**", "docs/**")),
        ("build: the profile build", BOUNDS.replace("`build`", "`other`")),
        ("review: the profile review", BOUNDS.replace("`review`", "`other`")),
        ("providers: build's, anthropic,", BOUNDS.replace("`anthropic`", "`openai`")),
        ("dispatches: the stages agents authorized in the phase take 0; 12 more pass 5", BOUNDS.replace("12", "5")),
        ("minutes: the stages agents authorized in the phase take 0; 240 more pass 239", BOUNDS.replace("240", "239")),
        ("tokens: the stage's budget sets none", format!("{BOUNDS}- tokens: 1000\n")),
        ("dispatches: the phase declares none", BOUNDS.replace("- dispatches: 12\n", "")),
        ("Phase 1: the first: colour:", format!("{BOUNDS}- colour: red\n")),
        ("Phase 1: the first: minutes:", BOUNDS.replace("240", "many")),
        ("paths:", BOUNDS.replace("`src/**`", "`src/*`")),
    ] {
        approve(&fx, &bounds);
        exceeds(&fx, &strs(&authorize(&stage)), bound);
    }
    // A phase that declares no bounds lets an agent do nothing.
    approve(&fx, "");
    exceeds(&fx, &strs(&authorize(&stage)), "paths: src/** is not inside the phase's ()");
    // A check the task names, and one its stage defines, are no checks of the phase.
    approve(&fx, BOUNDS);
    let check = json!({"lint": {"command": ["true"], "network": false, "minutes": 1, "tools": []}});
    let (named, _) = proposed(&fx, json!({"checks": check}), json!({"checks": ["lint"]}));
    exceeds(&fx, &strs(&authorize(&named)), "checks: lint is none of the phase's");
    approve(&fx, &format!("{BOUNDS}- checks: `lint`\n"));
    exceeds(&fx, &strs(&authorize(&named)), "checks: the stage defines lint");
    // So is one its build profile requires through the task's own layer (F1B-2).
    let layered = json!({"settings": {"profiles.build.checks": ["extra"]}});
    let (required, _) = proposed(&fx, json!({}), layered);
    exceeds(&fx, &strs(&authorize(&required)), "checks: extra is none of the phase's");
    // The phase's budget holds every stage an agent authorizes in it: within, the first is authorized; the second,
    // its twelve dispatches more, passes the twenty.
    approve(&fx, &BOUNDS.replace("12", "20").replace("240", "480"));
    agent(&fx, &strs(&authorize(&stage)));
    let (second, alone) = proposed(&fx, json!({}), json!({}));
    exceeds(
        &fx,
        &strs(&authorize(&second)),
        "dispatches: the stages agents authorized in the phase take 12; 12 more pass 20",
    );
    // Nor is the budget passed task by task: an agent authorizes a task alone only in an authorized stage (F1B-1).
    exceeds(&fx, &strs(&authorize(&alone)), &format!("stage: {second} is not authorized"));
    // A task authorized within the bounds runs only within them.
    approve(&fx, &BOUNDS.replace("12", "20").replace("240", "480").replace("src/**", "docs/**"));
    exceeds(&fx, &["run", &task], "paths: src/**");
    // And is rejected only within them too (F1B-3).
    exceeds(&fx, &["reject", &task], "paths: src/**");
    // The person's own words and widenings inside an agent make the move the person's, which the agent carries and only
    // the SSH agent signs (formula 1d): with none here, it is refused, nothing written; without words, it has none.
    approve(&fx, &BOUNDS.replace("12", "20").replace("240", "480"));
    let mut said = authorize(&second);
    said.extend(["--say".into(), "Que siga.".into()]);
    refused_env(&fx, &strs(&said), &AGENT, "SIGNATURE_UNCONFIRMED", 1, "es");
    let mut widened = authorize(&second);
    widened.extend(["--widen".into(), "review.differentProvider".into()]);
    refused_env(&fx, &strs(&widened), &AGENT, "WORDS_MISSING", 1, "es");
    // A formula changed since its approval stops every agent's move, as it stops every run.
    fs::write(fx.domain.join("FORMULA.md"), formula(BOUNDS) + "\nChanged.\n").unwrap();
    refused_env(&fx, &["run", &task], &AGENT, "FORMULA_UNAPPROVED", 1, "es");
    fs::write(fx.domain.join("FORMULA.md"), formula(&BOUNDS.replace("12", "20").replace("240", "480"))).unwrap();
    // With the cut reported, no cut is in progress: the agent waits for the maestro's audit.
    ok(&fx.run_env(&["cut", "1a", "--report", "--json"], &AGENT));
    exceeds(&fx, &["run", &task], "no cut of the formula is in progress");
    exceeds(&fx, &["reject", &task], "no cut of the formula is in progress");
    exceeds(&fx, &["close", &stage], "no cut of the formula is in progress");
    // The maestro still moves as before, signed and with words.
    ok(&fx.run(&["reject", &task, "--say", "No sigue.", "--json"]));
}

/// Points 1 and 3, after the third review pass: the task a stage's `--run` starts is held to the bounds (F1B-6); a task
/// move holds its stage to the phase's current budget and checks (F1B-7); a widening the maestro signed is the agent's
/// to use, never to make (F1B-8); a budget's sum does not overflow (F1B-9).
#[test]
#[cfg_attr(fabrewk_cell, ignore = "host: nested confinement")]
fn formula_1b_1_3_a_task_move_holds_its_stage_and_the_grants_in_force() {
    let fx = inside("f1b-stage-moves", BOUNDS);
    // F1B-6: a task the maestro authorized alone, in a stage the agent authorizes with --run once the paths narrow.
    let (stage, task) = proposed(&fx, json!({}), json!({}));
    ok(&fx.run(&["authorize", &task, "--seen", &shown(&fx, &task), "--say", "Que corra.", "--json"]));
    approve(&fx, &BOUNDS.replace("src/**", "docs/**"));
    exceeds(&fx, &["authorize", &stage, "--seen", &shown(&fx, &stage), "--run"], "paths: src/**");
    // F1B-7: the stage's reservation, within the phase when it was made, is held to the phase as it now is.
    approve(&fx, BOUNDS);
    let (stage, task) = proposed(&fx, json!({}), json!({}));
    agent(&fx, &["authorize", &stage, "--seen", &shown(&fx, &stage)]);
    approve(&fx, &BOUNDS.replace("12", "1").replace("240", "1"));
    exceeds(&fx, &["run", &task], "dispatches: the stages agents authorized in the phase take 0; 12 more pass 1");
    // And a check the stage defines, which the maestro authorized, is none of the phase's for the agent's run.
    approve(&fx, &BOUNDS.replace("12", "99").replace("240", "9999"));
    let check = json!({"lint": {"command": ["true"], "network": false, "minutes": 1, "tools": []}});
    let (stage, task) = proposed(&fx, json!({"checks": check}), json!({}));
    ok(&fx.run(&["authorize", &stage, "--seen", &shown(&fx, &stage), "--say", "Que corra.", "--json"]));
    exceeds(&fx, &["run", &task], "checks: the stage defines lint");
    // F1B-8: the maestro widens the build profile's minutes for a stage; the agent runs it with that grant.
    let widening = json!({"settings": {"profiles.build.minutes": 2}});
    let (stage, task) = proposed(&fx, json!({}), widening);
    refused_env(&fx, &["authorize", &stage, "--seen", &shown(&fx, &stage)], &AGENT, "WIDENING_UNNAMED", 1, "es");
    let widen = ["--widen", "profiles.build.minutes", "--say", "Dos minutos.", "--json"];
    ok(&fx.run(&[&["authorize", &stage, "--seen", &shown(&fx, &stage)][..], &widen].concat()));
    agent(&fx, &["run", &task]);
    assert_eq!(kinds(&fx, &task).last().unwrap(), "task-verified");
    // F1B-9: two reservations whose sum passes the largest count are refused, not taken as the bound.
    let max = u64::MAX.to_string();
    approve(&fx, &BOUNDS.replace("12", &max).replace("240", "9999"));
    let budget = |d: &str| json!({"budget": {"dispatches": d.parse::<u64>().unwrap(), "minutes": 1}});
    // The F1B-7 stage, which an agent authorized, and the F1B-8 one, whose task an agent ran, take twelve each (F1B-12):
    // this one takes the rest of the largest count.
    let (whole, _) = proposed(&fx, budget(&(u64::MAX - 24).to_string()), json!({}));
    agent(&fx, &["authorize", &whole, "--seen", &shown(&fx, &whole)]);
    let (one, _) = proposed(&fx, budget("1"), json!({}));
    exceeds(
        &fx,
        &["authorize", &one, "--seen", &shown(&fx, &one)],
        "dispatches: the stages agents authorized in the phase take",
    );
}

/// F1B-12: the phase's budget counts each stage agents work on in it once, whether an agent authorized the stage or
/// only moved its tasks: two stages a maestro authorized, each of twelve dispatches, take twenty-four of a phase's
/// twenty once the agent authorizes a task added to each.
#[test]
fn formula_1b_1_3_the_phase_counts_every_stage_its_agents_work_on() {
    let fx = inside("f1b-reservations", &BOUNDS.replace("12", "99").replace("240", "9999"));
    let mut added = Vec::new();
    for _ in 0..2 {
        let (stage, _) = proposed(&fx, json!({}), json!({}));
        ok(&fx.run(&["authorize", &stage, "--seen", &shown(&fx, &stage), "--say", "Que corra.", "--json"]));
        let head = fx.git(&["rev-parse", "HEAD"]);
        let task = json!({
            "lang": "en", "goal": "More.", "requirements": [{"text": "It builds.", "criterion": "it builds"}],
            "base": head, "dependencies": [], "allowed": ["src/**"], "profiles": {"build": "build", "review": "review"},
            "checks": [], "limits": {"rounds": 3, "dispatches": 6, "minutes": 120}, "delegationLanguage": "en",
            "settings": {},
        });
        let doc = agent(&fx, &["propose", &outside(&fx, "more.json", &json!({"stage": stage, "tasks": [task]}))]);
        added.push(doc["tasks"][0]["id"].as_str().unwrap().to_owned());
    }
    // A proposal an agent rejects, never authorized or run, reserves nothing (F1B-14): a stage of 120 dispatches whose
    // task the agent rejects leaves the phase's twenty whole.
    let (large, unused) = proposed(&fx, json!({"budget": {"dispatches": 120, "minutes": 2400}}), json!({}));
    agent(&fx, &["reject", &unused]);
    assert_eq!(fx.events(&format!("stage-{large}")).len(), 1);
    approve(&fx, &BOUNDS.replace("12", "20").replace("240", "480"));
    agent(&fx, &["authorize", &added[0], "--seen", &shown(&fx, &added[0])]);
    exceeds(
        &fx,
        &["authorize", &added[1], "--seen", &shown(&fx, &added[1])],
        "dispatches: the stages agents authorized in the phase take 12; 12 more pass 20",
    );
}

/// Points 3 and 4: an agent accepts only a verified task, and a task halted with no progress waits for the maestro,
/// whose alternatives the formula names.
#[test]
#[cfg_attr(fabrewk_cell, ignore = "host: nested confinement")]
fn formula_1b_3_4_a_halt_with_no_progress_and_an_acceptance_unverified_wait_for_the_maestro() {
    let fx = inside("f1b-progress", BOUNDS);
    let findings: Vec<Value> = (1..=2)
        .map(|i| json!({"severity": "blocking", "status": "confirmed", "path": "src/log.txt", "summary": format!("Same {i}")}))
        .collect();
    fx.reviewer(Some(&review(&json!({"verdict": "reject", "findings": findings}).to_string())));
    let (stage, task) = proposed(&fx, json!({}), json!({"limits": {"rounds": 3, "dispatches": 6, "minutes": 120}}));
    agent(&fx, &["authorize", &stage, "--seen", &shown(&fx, &stage), "--run"]);
    let halted = fx.events(&format!("task-{task}")).pop().unwrap();
    assert_eq!((&halted["kind"], &halted["payload"]["code"]), (&json!("task-halted"), &json!("NO_PROGRESS")));
    assert!(waiting(&fx).contains(&(task.clone(), "maestro".into())), "{:?}", waiting(&fx));
    exceeds(&fx, &["authorize", &task, "--seen", &shown(&fx, &task)], "progress: ");
    // The branch brought to the candidate by hand makes the halted task acceptable to a maestro, never to an agent.
    // A cherry-pick in `published`, so that the record's commits stay (PD-44).
    fx.git(&["cherry-pick", &format!("fabrewk/{task}")]);
    exceeds(
        &fx,
        &["accept", &task, "--seen", &accepting(&fx, &task)],
        "acceptance: an agent accepts only a verified task",
    );
}

// ---- Point 5: the person's moves that remain -------------------------------------------------------------------------

/// Formula 1d supersedes the refusal inside an agent for a move it carries with the person's words: refused when the
/// SSH agent does not sign it, as here, where none is reachable; an extension carries none.
#[test]
fn formula_1b_5_the_persons_moves_that_remain_are_refused_inside_an_agent() {
    let fx = inside("f1b-persons", BOUNDS);
    fs::write(fx.domain.join("FORMULA.md"), formula(BOUNDS) + "\nChanged.\n").unwrap();
    for args in [
        vec!["approve", "formula"],
        vec!["approve", "formula", "--say", "La apruebo."],
        vec!["adopt", "--say", "La adopto."],
        vec!["discard", "p-00000000", "--say", "No."],
    ] {
        let e = refused_env(&fx, &args, &[("FABREWK_EXTENSION", "x")], "AGENT_ENVIRONMENT", 1, "es");
        assert!(e["detail"].as_str().unwrap().contains("FABREWK_EXTENSION"), "{args:?}: {e}");
        for env in [("CLAUDECODE", "1"), ("CODEX_SANDBOX", "seatbelt")] {
            let code = if args.contains(&"--say") { "SIGNATURE_UNCONFIRMED" } else { "WORDS_MISSING" };
            let code = if args[0] == "discard" { "PROPOSAL_UNKNOWN" } else { code };
            refused_env(&fx, &args, &[env], code, 1, "es");
        }
    }
    // An extension makes no move an agent may make either.
    let (stage, _) = {
        fs::write(fx.domain.join("FORMULA.md"), formula(BOUNDS)).unwrap();
        proposed(&fx, json!({}), json!({}))
    };
    let shown = shown(&fx, &stage);
    refused_env(
        &fx,
        &["authorize", &stage, "--seen", &shown],
        &[("FABREWK_EXTENSION", "x")],
        "AGENT_ENVIRONMENT",
        1,
        "es",
    );
}

/// Formula 1h point 3: the maestro's confirmation of this machine's data, given on a terminal without its words, first
/// shows what Fabrewk would write, then asks for them.
#[test]
#[cfg_attr(fabrewk_cell, ignore = "host: a terminal")]
fn formula_1h_3_the_machines_data_is_shown_before_the_words_are_asked() {
    let fx = fixture("f1h-machine", "published");
    let file = fx.home.join("machine.proposed.toml");
    fs::write(&file, "[host.runs.suite]\njobs = 2\n").unwrap();
    let mut c = std::process::Command::new("python3");
    isolate(&mut c, &fx.home, fx.path.as_deref());
    c.current_dir(&fx.root).args(["-I", "-c", DRIVE, env!("CARGO_BIN_EXE_fabrewk"), "machine", file.to_str().unwrap()]);
    let mut child = c.stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().unwrap();
    std::io::Write::write_all(&mut child.stdin.take().unwrap(), b"Confirmo los datos.\n").unwrap();
    let out = child.wait_with_output().unwrap();
    let shown = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
    assert_eq!(out.status.code(), Some(0), "{shown}");
    let asked = fabrewk_core::cli::say("es", "words.ask", &[("kind", &format!("machine {}", file.display()))]);
    let preview = shown.find("host.runs.suite.jobs = 2 (nuevo)");
    assert!(preview.is_some_and(|at| shown.find(&asked).is_some_and(|ask| at < ask)), "{shown}");
    assert_eq!(fs::read_to_string(fx.folder().join("machine.toml")).unwrap(), "[host.runs.suite]\njobs = 2\n");
    let confirmation: Value =
        serde_json::from_slice(&fs::read(fx.folder().join("machine.confirmation")).unwrap()).unwrap();
    assert_eq!(confirmation["say"]["text"], "Confirmo los datos.");
    // A file changed after it was shown is not what the words confirm: refused, nothing written (F1H-4).
    const CHANGE: &str = r#"
import os, pty, sys
pid, fd = pty.fork()
if pid == 0:
    os.execv(sys.argv[4], sys.argv[4:])
out = b""
marker = sys.argv[3].encode()
while marker not in out:
    try:
        chunk = os.read(fd, 65536)
    except OSError:
        break
    if not chunk:
        break
    out += chunk
if marker in out:
    open(sys.argv[1], "w").write(sys.argv[2])
    os.write(fd, b"Confirmo los datos.\n\x04")
while True:
    try:
        chunk = os.read(fd, 65536)
    except OSError:
        break
    if not chunk:
        break
    out += chunk
_, status = os.waitpid(pid, 0)
sys.stdout.buffer.write(out)
sys.exit(os.waitstatus_to_exitcode(status))
"#;
    fs::write(&file, "[host.runs.build]\njobs = 1\n").unwrap();
    let mut c = std::process::Command::new("python3");
    isolate(&mut c, &fx.home, fx.path.as_deref());
    let path = file.to_str().unwrap();
    let typed = |marker: &str| {
        let mut c = std::process::Command::new("python3");
        isolate(&mut c, &fx.home, fx.path.as_deref());
        c.current_dir(&fx.root).args(["-I", "-c", CHANGE, path, "[host.runs.build]\njobs = 3\n", marker]);
        let out = c.args([env!("CARGO_BIN_EXE_fabrewk"), "machine", path]).output().unwrap();
        (out.status.code(), String::from_utf8_lossy(&out.stdout).into_owned())
    };
    let (status, shown) = typed("(nuevo)");
    assert!(status == Some(1) && shown.contains("MACHINE_CHANGED"), "{shown}");
    assert_eq!(fs::read_to_string(fx.folder().join("machine.toml")).unwrap(), "[host.runs.suite]\njobs = 2\n");
    // Nor are words asked when nothing could be shown: a file that appears while they would be typed is never signed
    // (F1H-4).
    fs::remove_file(&file).unwrap();
    let (status, shown) = typed(asked.trim_end());
    assert!(status != Some(0) && !shown.contains(asked.trim_end()), "{shown}");
    assert_eq!(fs::read_to_string(fx.folder().join("machine.toml")).unwrap(), "[host.runs.suite]\njobs = 2\n");
}

/// Point 5: a person's move given without its words, on a terminal, asks for them; an authorization without
/// `--seen` first shows what it binds, which the move then binds. With no terminal it stays `WORDS_MISSING`.
#[test]
#[cfg_attr(fabrewk_cell, ignore = "host: a terminal")]
fn formula_1b_5_a_persons_move_asks_for_the_words_on_a_terminal() {
    let fx = fixture("f1b-asked", "published");
    fs::write(fx.domain.join("FORMULA.md"), formula(BOUNDS)).unwrap();
    refused(&fx, &["approve", "formula"], "WORDS_MISSING", 1, "es");
    let typed = |args: &[&str], line: &str| {
        let mut c = std::process::Command::new("python3");
        isolate(&mut c, &fx.home, fx.path.as_deref());
        c.current_dir(&fx.root).args(["-I", "-c", DRIVE, env!("CARGO_BIN_EXE_fabrewk")]).args(args);
        let mut child = c.stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().unwrap();
        std::io::Write::write_all(&mut child.stdin.take().unwrap(), format!("{line}\n").as_bytes()).unwrap();
        let out = child.wait_with_output().unwrap();
        (out.status.code(), String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n"))
    };
    let (status, shown) = typed(&["approve", "formula"], "La apruebo, a mano.");
    assert_eq!(status, Some(0), "{shown}");
    assert!(shown.contains(&fabrewk_core::cli::say("es", "words.ask", &[("kind", "approve formula")])), "{shown}");
    let approved = fx.events("formula").pop().unwrap();
    assert_eq!(approved["say"], json!({"text": "La apruebo, a mano.", "lang": "es-MX"}));
    // The authorization shows what it binds, as status shows it, and binds it.
    let doc = fx.run(&["propose", &plan(&fx), "--json"]).doc();
    let stage = doc["stage"]["id"].as_str().unwrap().to_owned();
    let bound = fx.run(&["status", &stage, "--json"]).doc()["shown"].clone();
    let (status, out) = typed(&["authorize", &stage], "Que siga.");
    assert_eq!(status, Some(0), "{out}");
    // The whole binding, before the words are asked (F1B-13).
    let whole = fabrewk_core::cli::printable(bound["text"].as_str().unwrap());
    let asked = fabrewk_core::cli::say("es", "words.ask", &[("kind", &format!("authorize {stage}"))]);
    assert!(out.find(&whole).is_some_and(|at| out.find(&asked).is_some_and(|ask| at < ask)), "{out}");
    let authorized = fx.events(&format!("stage-{stage}")).pop().unwrap();
    assert_eq!((&authorized["payload"]["shown"], &authorized["say"]["text"]), (&bound["digest"], &json!("Que siga.")));
    // Given its words but not `--seen`, the terminal still shows what it binds, and the move binds it (F1B-5).
    let doc2 = fx.run(&["propose", &plan(&fx), "--json"]).doc();
    let other = doc2["stage"]["id"].as_str().unwrap().to_owned();
    let bound = fx.run(&["status", &other, "--json"]).doc()["shown"].clone();
    let (status, out) = typed(&["authorize", &other, "--say", "Que siga."], "");
    assert_eq!(status, Some(0), "{out}");
    assert!(out.contains(&fabrewk_core::cli::printable(bound["text"].as_str().unwrap())), "{out}");
    assert_eq!(fx.events(&format!("stage-{other}")).pop().unwrap()["payload"]["shown"], bound["digest"]);
    // A binding the terminal could not show is not taken as seen (F1B-10): the move refuses, with nothing written.
    let doc3 = fx.run(&["propose", &plan(&fx), "--json"]).doc();
    let unseen = doc3["stage"]["id"].as_str().unwrap().to_owned();
    let mut c = std::process::Command::new("python3");
    isolate(&mut c, &fx.home, fx.path.as_deref());
    let inner = format!("exec {} authorize {unseen} --say 'Que siga.' 2>/dev/full", env!("CARGO_BIN_EXE_fabrewk"));
    c.current_dir(&fx.root).args(["-I", "-c", DRIVE, "/bin/sh", "-c", &inner]);
    let out = c.stdin(std::process::Stdio::null()).output().unwrap();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(fx.events(&format!("stage-{unseen}")).len(), 1);
    // An empty line is no words.
    let (status, out) = typed(&["reject", doc["tasks"][0]["id"].as_str().unwrap()], "  ");
    assert_eq!(status, Some(1), "{out}");
    assert!(out.contains("WORDS_MISSING"), "{out}");
}

// ---- Point 2: the record's checks of an agent's move ---------------------------------------------------------------

/// An agent's move cites an approval of the formula and a cut opened; one that cites none, or a person's that cites
/// the formula, does not replay.
#[test]
fn formula_1b_2_an_agents_move_cites_the_approval_and_a_persons_does_not() {
    let fx = inside("f1b-replay", BOUNDS);
    let (stage, _) = proposed(&fx, json!({}), json!({}));
    let policy = sha256_hex(fs::read_to_string(fx.domain.join("settings.toml")).unwrap().as_bytes());
    let events = fx.events(&format!("stage-{stage}"));
    let head = json!({"seq": 1, "digest": sha256_hex(&encode(&events[0]).unwrap())});
    let digest = fabrewk_core::record::subject_digest(&events[0]["payload"]).unwrap();
    let actor = json!({"kind": "agent", "tool": "claude-code", "provider": "anthropic", "modelRequested": null, "modelObserved": null});
    let payload = |cites: Value| {
        let mut p = json!({"stage": stage, "digest": digest, "head": head, "tasks": [], "shown": "0".repeat(64), "widened": []});
        if !cites.is_null() {
            p["formula"] = cites;
        }
        p
    };
    let write = |actor: &Value, p: Value| {
        let mut s = Session::begin(&fx.domain, None, &fabrewk_core::identity::PolicyVerifier).unwrap();
        // A person's with their words and signature, so that only what is tested refuses it (F1B-11).
        let person = actor["kind"] == "person";
        let say = person.then(|| fabrewk_core::record::Say { text: "Lo decido.".into(), lang: "es-MX".into() });
        let signer = person.then(|| fx.signer());
        let d = Draft {
            kind: "stage-authorized".into(),
            actor: actor.clone(),
            policy: policy.clone(),
            instance: "SHA256:fixture".into(),
            say,
            payload: p,
        };
        let stream = format!("stage-{stage}");
        let head = s.head(&stream).unwrap();
        s.append(&stream, head.as_ref(), &d, signer.as_ref().map(|k| k as _)).map(drop).map_err(|e| e.detail())
    };
    // Written as an event file, an agent's move without a citation is refused before it is written; a person's that
    // cites the formula, too.
    let refused = write(&actor, payload(Value::Null)).unwrap_err();
    assert!(refused.contains("an agent's move cites the formula"), "{refused}");
    let person = json!({"kind": "person", "alias": "xel", "role": "maestro"});
    let cites = json!({"seq": 1, "digest": "0".repeat(64), "cut": "1a"});
    let refused = write(&person, payload(cites.clone())).unwrap_err();
    assert!(refused.contains("an agent's move cites the formula, and a person's does not"), "{refused}");
    // An agent's that names a widening, a person's extraordinary authorization, too (G1).
    let mut widened = payload(cites.clone());
    widened["widened"] = json!(["review.differentProvider"]);
    let refused = write(&actor, widened).unwrap_err();
    assert!(refused.contains("an agent's move names no widening"), "{refused}");
    // One that cites an approval the formula's stream does not hold is written, and the replay refuses it.
    write(&actor, payload(cites)).unwrap();
    let doc = fx.run(&["check", "--json"]).doc();
    let found = doc["findings"].as_array().unwrap().iter().filter(|f| f["code"] == "RECORD_TRANSITION_INVALID");
    let details: Vec<&str> = found.filter_map(|f| f["detail"].as_str()).collect();
    assert!(details.iter().any(|d| d.contains("cites no approval of the formula")), "{doc}");
}

/// F1B-4: an agent's move that cites the approval in force and a cut recorded only as reported, never opened, does not
/// replay.
#[test]
fn formula_1b_2_an_agents_move_cites_a_cut_opened() {
    let fx = inside("f1b-replay-cut", BOUNDS);
    let (stage, _) = proposed(&fx, json!({}), json!({}));
    let policy = sha256_hex(fs::read_to_string(fx.domain.join("settings.toml")).unwrap().as_bytes());
    let formula = fx.events("formula");
    let approval = formula.iter().rfind(|e| e["kind"] == "formula-approved").unwrap();
    let mut s = Session::begin(&fx.domain, None, &fabrewk_core::identity::PolicyVerifier).unwrap();
    let draft = |kind: &str, actor: Value, payload: Value| Draft {
        kind: kind.into(),
        actor,
        policy: policy.clone(),
        instance: "SHA256:fixture".into(),
        say: None,
        payload,
    };
    let reported = json!({"cut": "2a", "phase": "Phase 2: the next", "title": "Later", "reported": true, "formula": approval["payload"]["digest"]});
    let head = s.head("formula").unwrap();
    s.append("formula", head.as_ref(), &draft("cut-recorded", json!({"kind": "fabrewk"}), reported), None).unwrap();
    let events = fx.events(&format!("stage-{stage}"));
    let cites = json!({"seq": approval["seq"], "digest": sha256_hex(&encode(approval).unwrap()), "cut": "2a"});
    let payload = json!({
        "stage": stage, "digest": fabrewk_core::record::subject_digest(&events[0]["payload"]).unwrap(),
        "head": {"seq": 1, "digest": sha256_hex(&encode(&events[0]).unwrap())}, "tasks": [], "shown": "0".repeat(64),
        "widened": [], "formula": cites,
    });
    let actor = json!({"kind": "agent", "tool": "claude-code", "provider": "anthropic", "modelRequested": null, "modelObserved": null});
    let stream = format!("stage-{stage}");
    let head = s.head(&stream).unwrap();
    s.append(&stream, head.as_ref(), &draft("stage-authorized", actor, payload), None).unwrap();
    drop(s);
    let doc = fx.run(&["check", "--json"]).doc();
    let found = doc["findings"].as_array().unwrap().iter().filter(|f| f["code"] == "RECORD_TRANSITION_INVALID");
    let details: Vec<&str> = found.filter_map(|f| f["detail"].as_str()).collect();
    assert!(details.iter().any(|d| d.contains("a cut never opened")), "{doc}");
}

// ---- Point 6: the base rules -------------------------------------------------------------------------------------------

#[test]
fn formula_1b_6_rules_1_and_7_name_the_formula_and_the_persons_moves_that_remain() {
    let fx = Fx::new("f1b-rules", "published");
    let rules = fs::read_to_string(fx.domain.join("RULES.md")).unwrap();
    let rule = |n: usize| rules.lines().find(|l| l.starts_with(&format!("{n}. "))).unwrap().to_owned();
    assert!(rule(1).contains("the alambique is the authority of substance"), "{}", rule(1));
    assert!(rule(1).contains("The approved formula is what the agents follow"), "{}", rule(1));
    assert!(!rule(1).contains("An agent makes no change that is not signed"), "{}", rule(1));
    let seven = rule(7);
    assert!(seven.contains("Approving the alambique and the formula, adopting the policy, discarding a proposal, auditing a cut, and the extraordinary authorizations (a widening, a release)"), "{seven}");
    for gone in ["Authorizing", "accepting", "rejecting", "closing"] {
        assert!(!seven.contains(gone), "{seven}");
    }
}
