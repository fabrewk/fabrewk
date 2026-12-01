//! The formula's subphase 1d through the built binary (FORMULA.md, "1d. The maestro's moves from the chat"): each of
//! the maestro's moves carried by an agent with the maestro's words as given, and signed by an SSH agent of the test's
//! own that holds the maestro's key with a confirmation on each use, which the test gives or denies: recorded when it
//! is given, refused with nothing written when it is denied, when the SSH agent does not hold the key, and when there
//! is none (points 1 to 3); a cut opened only once the previous one is accepted, with the audit's three verdicts, and
//! the replay holding the formula's stream to that order (point 4). Base rule 7 (point 5) is held by the autonomy
//! tests. Every refusal asserts that nothing was written (11.2 rule 4).

mod common;

use common::flow::*;
use common::*;
use fabrewk_core::record::{Draft, Say, Session, sha256_hex};
use serde_json::{Value, json};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

/// The environment of a process inside Claude Code, the integrator.
const AGENT: (&str, &str) = ("CLAUDECODE", "1");

const SAY: &str = "La apruebo: es la hoja de ruta.";

/// A formula of two cuts.
const FORMULA: &str = "# Formula\n\nHow it works.\n\n## Phase 1: the first\n\n### 1a. The first cut\n\n1. Do it.\n\n\
                       ### 1b. The second cut\n\n1. Then this.\n";

fn ok(ran: &Ran) {
    assert_eq!(ran.status, 0, "{ran:?}");
}

/// An SSH agent of the test's own, its socket in a short directory of `/tmp` (a socket's path holds at most 108
/// bytes). It asks a program of the test's on each use of a key added with a confirmation, which answers yes or no and
/// counts the questions. It is ended on drop.
struct SshAgent {
    child: Child,
    dir: PathBuf,
    asked: PathBuf,
}

impl SshAgent {
    /// An agent whose confirmations `yes` answers, holding `key` with a confirmation on each use when one is given.
    fn start(fx: &Fx, yes: bool, key: Option<&Path>) -> SshAgent {
        static N: AtomicUsize = AtomicUsize::new(0);
        let n = N.fetch_add(1, Ordering::SeqCst);
        let dir = PathBuf::from(format!("/tmp/fbk-{}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();
        let base = fx.root.parent().unwrap();
        let (ask, asked) = (base.join(format!("ask-{n}")), base.join(format!("asked-{n}")));
        let answer = if yes { 0 } else { 1 };
        fs::write(&ask, format!("#!/bin/sh\necho \"$SSH_ASKPASS_PROMPT\" >> '{}'\nexit {answer}\n", asked.display()))
            .unwrap();
        fs::set_permissions(&ask, fs::Permissions::from_mode(0o755)).unwrap();
        let sock = dir.join("s");
        let mut c = Command::new("ssh-agent");
        isolate(&mut c, &fx.home, None);
        c.env("SSH_ASKPASS", &ask).env("SSH_ASKPASS_REQUIRE", "force").env("DISPLAY", ":0");
        let child = c.args(["-D", "-a"]).arg(&sock).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
        for _ in 0..200 {
            if sock.exists() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        let agent = SshAgent { child, dir, asked };
        if let Some(key) = key {
            let mut c = Command::new("ssh-add");
            isolate(&mut c, &fx.home, None);
            let out = c.env("SSH_AUTH_SOCK", agent.sock()).args(["-q", "-c"]).arg(key).output().unwrap();
            assert!(out.status.success(), "{out:?}");
        }
        agent
    }

    fn sock(&self) -> String {
        self.dir.join("s").to_str().unwrap().to_owned()
    }

    /// How many times it asked for a confirmation, each one a use of the key.
    fn asked(&self) -> usize {
        fs::read_to_string(&self.asked).map(|t| t.lines().filter(|l| *l == "confirm").count()).unwrap_or(0)
    }
}

impl Drop for SshAgent {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = fs::remove_dir_all(&self.dir);
    }
}

/// An alambique edit of the fixture's point `1.m`, to `text`, from its baseline [`DOC`].
fn edit(m: u64, text: &str) -> Value {
    let old = if m == 1 { "**1.1. A:** first." } else { "**1.2. B:** second." };
    let result = DOC.replace(old, text);
    json!({"target": "alambique", "base": sha256_hex(DOC.as_bytes()), "keys": [], "result": sha256_hex(result.as_bytes()),
           "units": [unit("point", 1, Some(m), text)]})
}

/// A stage of one task of the fixture's profiles whose settings `widen`, proposed by the agent; gives the stage's and
/// the task's identifiers.
fn proposed(fx: &Fx, widen: Value) -> (String, String) {
    let head = fx.git(&["rev-parse", "HEAD"]);
    let stage = json!({"lang": "en", "goal": "Build it.", "budget": {"dispatches": 12, "minutes": 240}, "checks": {}, "settings": {}});
    let task = json!({
        "lang": "en", "goal": "Make it.", "requirements": [{"text": "It builds.", "criterion": "it builds"}],
        "base": head, "dependencies": [], "allowed": ["src/**"], "profiles": {"build": "build", "review": "review"},
        "checks": [], "limits": {"rounds": 3, "dispatches": 6, "minutes": 120}, "delegationLanguage": "en",
        "settings": widen,
    });
    let plan = outside(fx, "plan.json", &json!({"stage": stage, "tasks": [task]}));
    let ran = fx.run_env(&["propose", &plan, "--json"], &[AGENT]);
    ok(&ran);
    let doc = ran.doc();
    (doc["stage"]["id"].as_str().unwrap().to_owned(), doc["tasks"][0]["id"].as_str().unwrap().to_owned())
}

// ---- Points 1 to 3: the maestro's moves, carried by an agent and signed with a confirmation -------------------------

#[test]
#[cfg_attr(fabrewk_cell, ignore = "host: nested confinement")]
fn formula_1d_1_3_each_move_carried_by_an_agent_is_recorded_once_confirmed_and_refused_otherwise() {
    let fx = fixture("d1-carried", "published");
    let key = fx.keys.join("xel");
    let (yes, no, empty) = (
        SshAgent::start(&fx, true, Some(&key)),
        SshAgent::start(&fx, false, Some(&key)),
        SshAgent::start(&fx, true, None),
    );
    let (no_sock, empty_sock, yes_sock) = (no.sock(), empty.sock(), yes.sock());
    // The move `args` carried with `words`: refused with nothing written when the use of the key is denied, when the
    // SSH agent does not hold it and when there is no SSH agent; then recorded in `stream` once the use is confirmed,
    // the maestro's words as given, the person its actor and the agent its carrier. Gives the event.
    let carried = |args: &[&str], words: &str, stream: &str| -> Value {
        let all: Vec<&str> = [args, &["--say", words]].concat();
        for env in [
            vec![AGENT, ("SSH_AUTH_SOCK", no_sock.as_str())],
            vec![AGENT, ("SSH_AUTH_SOCK", empty_sock.as_str())],
            vec![AGENT],
        ] {
            refused_env(&fx, &all, &env, "SIGNATURE_UNCONFIRMED", 1, "es");
        }
        let asked = yes.asked();
        let ran = fx.run_env(&[&all[..], &["--json"]].concat(), &[AGENT, ("SSH_AUTH_SOCK", yes_sock.as_str())]);
        ok(&ran);
        assert!(yes.asked() > asked, "{args:?}: the use of the key asked for its confirmation");
        let e = fx.events(stream).into_iter().rev().find(|e| e["actor"]["kind"] == "person").unwrap();
        let carrier = json!({"tool": "claude-code", "provider": "anthropic"});
        let actor = json!({"kind": "person", "alias": "xel", "role": "maestro", "carrier": carrier});
        assert_eq!((&e["actor"], &e["say"]["text"]), (&actor, &json!(words)), "{args:?}: {e}");
        e
    };
    assert!(no.asked() == 0 && empty.asked() == 0);
    // Approving the formula.
    fs::write(fx.domain.join("FORMULA.md"), FORMULA).unwrap();
    let e = carried(&["approve", "formula"], "La apruebo, como te dije en el chat.", "formula");
    assert_eq!(e["kind"], "formula-approved");
    assert!(no.asked() > 0, "the denied confirmations were asked");
    // Approving an edit of the alambique, and discarding another.
    let answer = answer(&fx, "xel", &[(1, edit(1, "**1.1. A:** primero.")), (2, edit(2, "**1.2. B:** segundo."))]);
    let ran = fx.run_env(&["sweep", "xel", "--answer", &answer, "--json"], &[AGENT]);
    ok(&ran);
    let ids: Vec<String> =
        ran.doc()["proposals"].as_array().unwrap().iter().map(|p| p.as_str().unwrap().to_owned()).collect();
    let e = carried(&["approve", &ids[0]], "Sí, esa redacción.", "alambique");
    assert_eq!(e["kind"], "proposal-incorporated");
    assert!(fs::read_to_string(fx.domain.join("ALAMBIQUE.md")).unwrap().contains("**1.1. A:** primero."));
    let e = carried(&["discard", &ids[1]], "Esa no, la descarto.", "fermento-xel");
    assert_eq!(e["kind"], "proposal-discarded");
    // Adopting the policy.
    let policy = fs::read_to_string(fx.domain.join("settings.toml")).unwrap();
    fx.edit_policy(&format!("{policy}\n[limits]\nrounds = 2\n"));
    let e = carried(&["adopt"], "Adopto el límite de dos rondas.", "project");
    assert_eq!(e["kind"], "policy-adopted");
    // An extraordinary authorization: a widening.
    let (stage, task) = proposed(&fx, json!({"profiles.build.minutes": 2}));
    let seen = shown(&fx, &stage);
    let widen = ["authorize", &stage, "--seen", &seen, "--widen", "profiles.build.minutes"];
    let e = carried(&widen, "Le doy dos minutos más.", &format!("stage-{stage}"));
    assert_eq!(
        (e["kind"].as_str(), &e["payload"]["widened"]),
        (Some("stage-authorized"), &json!(["profiles.build.minutes"]))
    );
    // The moves the formula delegates, made with the maestro's words: a run, an acceptance, a rejection and a close
    // (F1D-2). A run refused dispatches nothing: its events are signed before it starts.
    let e = carried(&["run", &task], "Que corra.", &format!("task-{task}"));
    assert_eq!(e["kind"], "run-started");
    assert_eq!(kinds(&fx, &task).last().unwrap(), "task-verified");
    let e = carried(&["accept", &task, "--seen", &accepting(&fx, &task)], "La acepto.", &format!("task-{task}"));
    assert_eq!(e["kind"], "task-accepted");
    assert_eq!(kinds(&fx, &task).last().unwrap(), "task-integrated");
    let (other, dropped) = proposed(&fx, json!({}));
    let shown_other = shown(&fx, &other);
    carried(&["authorize", &other, "--seen", &shown_other], "Autorizada.", &format!("stage-{other}"));
    let e = carried(&["reject", &dropped], "Ya no hace falta.", &format!("task-{dropped}"));
    assert_eq!(e["kind"], "task-rejected");
    ok(&fx.run_env(&["sweep", "xel", "--answer", &common::flow::answer(&fx, "xel", &[]), "--json"], &[AGENT]));
    let e = carried(&["close", &stage], "Se cierra.", &format!("stage-{stage}"));
    assert_eq!(e["kind"], "stage-closed");
    // Accepting, rejecting and asking for changes at a cut, which the integrator opens and reports.
    let integrator = |args: &[&str]| ok(&fx.run_env(args, &[AGENT]));
    for (verdict, words) in [("changes", "Le falta un caso."), ("reject", "No, así no."), ("accept", "Lo acepto.")] {
        integrator(&["cut", "1a"]);
        integrator(&["cut", "1a", "--report"]);
        let e = carried(&["audit", "1a", "--verdict", verdict], words, "formula");
        assert_eq!((e["kind"].as_str(), &e["payload"]["verdict"]), (Some("cut-audited"), &json!(verdict)), "{e}");
    }
    integrator(&["cut", "1b"]);
    // Every signature verifies against the maestro's key in the policy in force, and status names the carrier.
    ok(&fx.run(&["check"]));
    let ran = fx.run(&["status", &stage]);
    assert!(ran.stdout.contains("xel (maestro), llevado por un agente (claude-code)"), "{ran:?}");
}

/// `args` run under strace, its opens and reads followed, with `env` added; its output and the trace.
fn traced(fx: &Fx, args: &[&str], env: &[(&str, &str)]) -> (std::process::Output, String) {
    let trace = fx.root.parent().unwrap().join("trace");
    let mut c = Command::new("strace");
    isolate(&mut c, &fx.home, None);
    c.envs(env.iter().copied());
    c.args(["-f", "-qq", "-e", "trace=execve,open,openat,openat2,read,close", "-o"]);
    c.arg(&trace).arg(env!("CARGO_BIN_EXE_fabrewk"));
    let out = c.args(args).current_dir(&fx.root).output().expect("strace is needed");
    (out, fs::read_to_string(trace).unwrap())
}

/// The most bytes read from `file` in any one opening of it, in a trace of [`traced`].
fn read_of(trace: &str, file: &Path) -> usize {
    let named = format!("\"{}\"", file.display());
    let (mut fd, mut now, mut most) = (None, 0, 0);
    for line in trace.lines() {
        let call = line.split_once(' ').map_or(line, |x| x.1);
        let result = call.rsplit_once("= ").and_then(|x| x.1.split(' ').next()?.parse::<i64>().ok());
        match fd {
            None if call.starts_with("openat(") && call.contains(&named) => {
                (fd, now) = (result.filter(|r| *r >= 0), 0);
            }
            Some(n) if call.starts_with(&format!("read({n},")) => now += result.unwrap_or(0).max(0) as usize,
            Some(n) if call.starts_with(&format!("close({n})")) => (fd, most) = (None, most.max(now)),
            _ => {}
        }
    }
    most
}

/// F1D-5: a file named `.pub` that holds a private key, in OpenSSH's armor or in PEM's, is read no further than its
/// first byte, and the move is refused: no public key is named. F1D-6: a `key::` literal is signed by the SSH agent alone, even in the
/// terminal, so a private key put beside its temporary public key is never taken.
#[test]
fn formula_1d_2_no_private_key_body_is_read_and_a_literal_signs_through_the_agent() {
    let fx = Fx::new("d1-bodies", "published");
    fs::write(fx.domain.join("FORMULA.md"), FORMULA).unwrap();
    let secret = fx.keys.join("secret.pub");
    fs::copy(fx.keys.join("xel"), &secret).unwrap();
    fs::copy(fx.keys.join("xel.pub"), fx.keys.join("secret.pub.pub")).unwrap();
    fx.git(&["config", "user.signingkey", secret.to_str().unwrap()]);
    let pem = fx.keys.join("pem.pub");
    fx.program("ssh-keygen", &["-q", "-t", "ecdsa", "-m", "PEM", "-N", "", "-f", pem.to_str().unwrap()]);
    for key in [&secret, &pem] {
        fx.git(&["config", "user.signingkey", key.to_str().unwrap()]);
        let (out, text) = traced(&fx, &["approve", "formula", "--say", SAY], &[AGENT]);
        assert!(!out.status.success() && String::from_utf8_lossy(&out.stderr).contains("ROLE_FORBIDDEN"), "{out:?}");
        let read = read_of(&text, key);
        assert!(text.contains(&format!("\"{}\"", key.display())) && read == 1, "{} bytes of {key:?} were read", read);
    }
    // A file that begins with no space for longer than any algorithm's name is read no further than 64 bytes (the
    // mutation run's survivor).
    let long = fx.keys.join("long.pub");
    fs::write(&long, format!("{} AAAA\n", "a".repeat(80))).unwrap();
    fx.git(&["config", "user.signingkey", long.to_str().unwrap()]);
    let (_, text) = traced(&fx, &["approve", "formula", "--say", SAY], &[AGENT]);
    assert_eq!(read_of(&text, &long), 64);
    // The literal, with the maestro's private key beside the temporary file it is written to.
    let literal = format!("key::{}", fs::read_to_string(fx.keys.join("xel.pub")).unwrap().trim());
    fx.git(&["config", "user.signingkey", &literal]);
    fs::create_dir_all(fx.domain.join("local/tmp")).unwrap();
    fs::copy(fx.keys.join("xel"), fx.domain.join("local/tmp/signing-key")).unwrap();
    refused(&fx, &["approve", "formula", "--say", SAY], "TOOL_FAILED", 1, "es");
    let yes = SshAgent::start(&fx, true, Some(&fx.keys.join("xel")));
    ok(&fx.run_env(&["approve", "formula", "--say", SAY], &[("SSH_AUTH_SOCK", &yes.sock())]));
    assert_eq!(yes.asked(), 1, "the SSH agent signed it");
}

/// F1D-1: the file Git's signing key names, when it is the private key's, is never opened by a carried move: only the
/// public key beside it is read, and only the SSH agent signs.
#[test]
fn formula_1d_2_a_carried_move_never_opens_the_private_key() {
    let fx = Fx::new("d1-private", "published");
    let private = fx.keys.join("xel");
    let yes = SshAgent::start(&fx, true, Some(&private));
    fx.git(&["config", "user.signingkey", private.to_str().unwrap()]);
    fs::write(fx.domain.join("FORMULA.md"), FORMULA).unwrap();
    let (out, text) = traced(&fx, &["approve", "formula", "--say", SAY], &[AGENT, ("SSH_AUTH_SOCK", &yes.sock())]);
    assert!(out.status.success(), "{out:?}");
    assert!(text.contains(&format!("execve(\"{}\"", env!("CARGO_BIN_EXE_fabrewk"))) && text.contains("ssh-keygen"));
    let named = format!("\"{}\"", private.display());
    assert!(!text.lines().any(|l| l.contains("open") && l.contains(&named)), "the private key was opened");
    assert!(text.contains(&format!("{}.pub", private.display())), "its public key is read");
    assert_eq!(yes.asked(), 1);
}

/// A move carried without the maestro's words has none to record, and no extension carries one.
#[test]
fn formula_1d_1_a_move_carried_without_words_or_inside_an_extension_is_refused() {
    let fx = Fx::new("d1-words", "published");
    let yes = SshAgent::start(&fx, true, Some(&fx.keys.join("xel")));
    fs::write(fx.domain.join("FORMULA.md"), FORMULA).unwrap();
    let sock = yes.sock();
    refused_env(&fx, &["approve", "formula"], &[AGENT, ("SSH_AUTH_SOCK", &sock)], "WORDS_MISSING", 1, "es");
    let extension = [("FABREWK_EXTENSION", "x"), ("SSH_AUTH_SOCK", sock.as_str())];
    refused_env(&fx, &["approve", "formula", "--say", SAY], &extension, "AGENT_ENVIRONMENT", 1, "es");
    refused_env(&fx, &["audit", "1a", "--verdict", "accept", "--say", SAY], &extension, "AGENT_ENVIRONMENT", 1, "es");
    assert_eq!(yes.asked(), 0, "nothing was signed");
    // A key the SSH agent holds that is no maestro's signs nothing either: the policy names the signer.
    fx.git(&["config", "user.signingkey", fx.keys.join("stranger.pub").to_str().unwrap()]);
    let stranger = SshAgent::start(&fx, true, Some(&fx.keys.join("stranger")));
    let sock = stranger.sock();
    refused_env(
        &fx,
        &["approve", "formula", "--say", SAY],
        &[AGENT, ("SSH_AUTH_SOCK", &sock)],
        "ROLE_FORBIDDEN",
        1,
        "en",
    );
    assert_eq!(stranger.asked(), 0, "refused before anything is signed");
}

// ---- Point 4: a cut opens only once the previous one is accepted ----------------------------------------------------

#[test]
fn formula_1d_4_a_cut_opens_only_once_the_previous_one_is_accepted() {
    let fx = Fx::new("d1-cuts", "published");
    fs::write(fx.domain.join("FORMULA.md"), FORMULA).unwrap();
    ok(&fx.run(&["approve", "formula", "--say", SAY]));
    let audit = |verdict: &'static str| vec!["audit", "1a", "--verdict", verdict, "--say", "Lo decido."];
    let detail = |e: Value| e["detail"].as_str().unwrap().to_owned();
    // Nothing waits for an audit before the integrator reports a cut done.
    let e = refused(&fx, &audit("accept"), "MOVE_NOT_ALLOWED", 1, "es");
    assert!(detail(e).contains("no cut waits for the maestro's audit"));
    ok(&fx.run(&["cut", "1a"]));
    refused(&fx, &audit("accept"), "MOVE_NOT_ALLOWED", 1, "es");
    ok(&fx.run(&["cut", "1a", "--report"]));
    // The verdict is required and is one of three; the cut audited is the one reported; the maestro audits it.
    let ran = fx.run(&["audit", "1a", "--say", SAY]);
    assert!(ran.status != 0 && ran.stderr.contains("--verdict"), "{ran:?}");
    let ran = fx.run(&["audit", "1a", "--verdict", "maybe", "--say", SAY]);
    assert!(ran.status != 0 && ran.stderr.contains("accept, reject, changes"), "{ran:?}");
    let e = refused(&fx, &["audit", "1b", "--verdict", "accept", "--say", SAY], "MOVE_NOT_ALLOWED", 1, "es");
    assert!(detail(e).contains("the cut that waits for the maestro's audit is 1a, not 1b"));
    refused(&fx, &["audit", "1a", "--verdict", "accept"], "WORDS_MISSING", 1, "es");
    fx.git(&["config", "user.signingkey", fx.keys.join("stranger.pub").to_str().unwrap()]);
    refused(&fx, &audit("accept"), "ROLE_FORBIDDEN", 1, "en");
    fx.git(&["config", "user.signingkey", fx.keys.join("xel.pub").to_str().unwrap()]);
    // No cut opens while 1a waits for its audit.
    let e = refused(&fx, &["cut", "1b"], "MOVE_NOT_ALLOWED", 1, "es");
    assert!(detail(e).contains("1a waits for the maestro's audit: a cut opens once it is accepted"));
    // Changes asked: 1a goes back to the integrator, who opens it again; no other cut opens, and it is audited once.
    ok(&fx.run(&audit("changes")));
    let status = fs::read_to_string(fx.domain.join("STATUS.md")).unwrap();
    assert!(status.contains("- Cut 1a, The first cut (Phase 1: the first): xel's audit at "), "{status}");
    let integrator = &status[status.find("### Waiting for the integrator").unwrap()..];
    assert!(
        integrator.contains("- Cut 1a of the formula, The first cut, was returned by the maestro's audit"),
        "{status}"
    );
    let doc = fx.run(&["status", "--json"]).doc();
    assert_eq!(doc["formula"]["cut"]["audit"]["verdict"], "changes", "{doc}");
    assert!(doc["waiting"].as_array().unwrap().iter().any(|w| w["what"] == "cut-returned" && w["who"] == "integrator"));
    assert!(doc["waiting"].as_array().unwrap().iter().all(|w| w["what"] != "cut-audit"), "{doc}");
    let e = refused(&fx, &["cut", "1b"], "MOVE_NOT_ALLOWED", 1, "es");
    assert!(detail(e).contains("the maestro's audit returned 1a: it opens again, corrected, before another"));
    refused(&fx, &audit("accept"), "MOVE_NOT_ALLOWED", 1, "es");
    refused(&fx, &["cut", "1a", "--report"], "MOVE_NOT_ALLOWED", 1, "es");
    ok(&fx.run(&["cut", "1a"]));
    ok(&fx.run(&["cut", "1a", "--report"]));
    // Rejected: the same again.
    ok(&fx.run(&audit("reject")));
    refused(&fx, &["cut", "1b"], "MOVE_NOT_ALLOWED", 1, "es");
    ok(&fx.run(&["cut", "1a"]));
    ok(&fx.run(&["cut", "1a", "--report"]));
    // Accepted: the next cut opens, and nothing waits for the cut.
    let ran = fx.run(&audit("accept"));
    ok(&ran);
    assert!(ran.stdout.contains(&fabrewk_core::cli::say("es", "audit.accept", &[("id", "1a")])), "{ran:?}");
    let status = fs::read_to_string(fx.domain.join("STATUS.md")).unwrap();
    assert!(status.contains("- Cut 1a, The first cut (Phase 1: the first), accepted by xel at "), "{status}");
    ok(&fx.run(&["cut", "1b"]));
    let doc = fx.run(&["status", "--json"]).doc();
    assert!(doc["waiting"].as_array().unwrap().iter().all(|w| !w["what"].as_str().unwrap().starts_with("cut-")));
    let kinds: Vec<String> = fx
        .events("formula")
        .iter()
        .map(|e| match e["payload"]["verdict"].as_str() {
            Some(v) => format!("audit {v}"),
            None => format!("{} {}", e["kind"].as_str().unwrap(), e["payload"]["reported"]),
        })
        .collect();
    let cut = |r: bool| format!("cut-recorded {r}");
    let expected = [
        "formula-approved null".to_owned(),
        cut(false),
        cut(true),
        "audit changes".into(),
        cut(false),
        cut(true),
        "audit reject".into(),
        cut(false),
        cut(true),
        "audit accept".into(),
        cut(false),
    ];
    assert_eq!(kinds, expected);
    ok(&fx.run(&["check"]));
}

/// The replay holds the formula's stream to point 4's order, and a carried move's actor to its shape: once an audit is
/// recorded, a cut opens only after the last one is accepted or returned to it; a cut is reported only while open,
/// and audited only once reported; before any audit, as the record held before 1d, a cut opens after another reported.
#[test]
fn formula_1d_4_the_replay_holds_the_cuts_to_their_order() {
    let maestro = json!({"kind": "person", "alias": "xel", "role": "maestro"});
    let fabrewk = json!({"kind": "fabrewk"});
    let digest = sha256_hex(FORMULA.as_bytes());
    let imported =
        (fabrewk.clone(), "formula-imported", json!({"commit": "a".repeat(40), "digest": digest, "alias": "xel"}));
    let cut = |id: &str, reported: bool| {
        let p =
            json!({"cut": id, "phase": "Phase 1: the first", "title": "T", "reported": reported, "formula": digest});
        (fabrewk.clone(), "cut-recorded", p)
    };
    let audit = |id: &str, verdict: &str, actor: &Value| {
        (actor.clone(), "cut-audited", json!({"cut": id, "verdict": verdict, "formula": digest}))
    };
    let order = "opens after the last one's acceptance, and is reported and audited in turn";
    let carried =
        json!({"kind": "person", "alias": "xel", "role": "maestro", "carrier": {"tool": "", "provider": "anthropic"}});
    for (name, events, why) in [
        // Before any audit, the record of 1a to 1c: valid.
        ("legacy", vec![imported.clone(), cut("1a", false), cut("1a", true), cut("1b", false)], None),
        // After an audit, a cut opened while the last waits for its audit.
        (
            "unaudited",
            vec![
                imported.clone(),
                cut("1a", false),
                cut("1a", true),
                audit("1a", "accept", &maestro),
                cut("1b", false),
                cut("1b", true),
                cut("1c", false),
            ],
            Some(order),
        ),
        // Another cut opened after the audit returned the last.
        (
            "returned",
            vec![
                imported.clone(),
                cut("1a", false),
                cut("1a", true),
                audit("1a", "reject", &maestro),
                cut("1b", false),
            ],
            Some(order),
        ),
        // An audit of a cut in progress, and of another than the one reported.
        ("open", vec![imported.clone(), cut("1a", false), audit("1a", "accept", &maestro)], Some(order)),
        (
            "other",
            vec![imported.clone(), cut("1a", false), cut("1a", true), audit("1b", "accept", &maestro)],
            Some(order),
        ),
        // A report of a cut not in progress.
        ("report", vec![imported.clone(), cut("1a", false), cut("1b", true)], Some(order)),
        // A carried move's actor whose carrier names no tool.
        (
            "carrier",
            vec![imported.clone(), cut("1a", false), cut("1a", true), audit("1a", "accept", &carried)],
            Some(""),
        ),
        // An audit whose verdict is none of the three, which the replay finds (the mutation run's survivor).
        (
            "verdict",
            vec![imported.clone(), cut("1a", false), cut("1a", true), audit("1a", "maybe", &maestro)],
            Some("is not valid"),
        ),
    ] {
        let fx = Fx::new(&format!("d1-order-{name}"), "published");
        let policy = sha256_hex(fs::read_to_string(fx.domain.join("settings.toml")).unwrap().as_bytes());
        let mut s = Session::begin(&fx.domain, None, &fabrewk_core::identity::PolicyVerifier).unwrap();
        for (actor, kind, payload) in events {
            let say = (actor["kind"] == "person").then(|| Say { text: "Lo decido.".into(), lang: "es-MX".into() });
            let signer = say.is_some().then(|| fx.signer());
            let d = Draft {
                kind: kind.into(),
                actor,
                policy: policy.clone(),
                instance: "SHA256:fixture".into(),
                say,
                payload,
            };
            let head = s.head("formula").unwrap();
            let appended = s.append("formula", head.as_ref(), &d, signer.as_ref().map(|k| k as _));
            // A carrier that names no tool is no actor of schema 1: the record refuses to write it.
            match why {
                Some("") if d.kind == "cut-audited" => {
                    let code = appended.err().and_then(|e| e.code());
                    assert_eq!(code, Some(fabrewk_core::Code::RecordVersionUnknown), "{name}");
                }
                _ => _ = appended.unwrap(),
            }
        }
        drop(s);
        let doc = fx.run(&["check", "--json"]).doc();
        let codes: Vec<&str> = doc["findings"].as_array().unwrap().iter().filter_map(|f| f["code"].as_str()).collect();
        match why {
            None => {
                let replay = ["RECORD_TRANSITION_INVALID", "RECORD_VERSION_UNKNOWN"];
                assert!(!codes.iter().any(|c| replay.contains(c)), "{name}: {doc}");
            }
            Some("") => {}
            Some(why) => {
                let found =
                    doc["findings"].as_array().unwrap().iter().filter(|f| f["code"] == "RECORD_TRANSITION_INVALID");
                let details: Vec<&str> = found.filter_map(|f| f["detail"].as_str()).collect();
                assert!(details.iter().any(|d| d.contains(why)), "{name}: {details:?} {doc}");
            }
        }
    }
}
