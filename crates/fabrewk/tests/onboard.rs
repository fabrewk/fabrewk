//! `fabrewk onboard` through the built binary on a pseudo-terminal (REQ-INS-4, REQ-INS-8's questions; D-097 points 8
//! and 9; part 10c): the questions in the language chosen, the warning shown, the whole plan, and `apply`'s own path
//! only after the catalogue's yes and the person's words; any other answer, an empty one or the end of input applies
//! nothing; `TERMINAL_REQUIRED` with no terminal.

mod common;

use common::*;
use fabrewk_core::cli::say;
use serde_json::json;
use std::io::Write;
use std::process::{Command, Stdio};

/// `onboard` on a pseudo-terminal, each of `lines` typed and ended, with `env` added.
fn onboard_env(fx: &Fx, lines: &[&str], env: &[(&str, &std::ffi::OsStr)]) -> Ran {
    let typed: String = lines.iter().map(|l| format!("{l}\n")).collect();
    onboard_typed(fx, &typed, env)
}

/// `onboard` on a pseudo-terminal, `typed` typed as it is, then the end of input.
fn onboard_typed(fx: &Fx, typed: &str, env: &[(&str, &std::ffi::OsStr)]) -> Ran {
    let mut c = Command::new("python3");
    isolate(&mut c, &fx.home, None);
    c.envs(env.iter().copied()).current_dir(&fx.root).args([
        "-I",
        "-c",
        DRIVE,
        env!("CARGO_BIN_EXE_fabrewk"),
        "onboard",
    ]);
    let mut child = c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(typed.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
    Ran { status: out.status.code().unwrap_or(-1), stdout, stderr: String::from_utf8_lossy(&out.stderr).into() }
}

fn onboard(fx: &Fx, lines: &[&str]) -> Ran {
    onboard_env(fx, lines, &[])
}

fn key(fx: &Fx) -> String {
    fx.keys.join("ana.pub").to_str().unwrap().to_owned()
}

/// The digest `assess` gives with `options`.
fn digest(fx: &Fx, options: &[&str]) -> String {
    let ran = fx.run(&[&["assess", "--json"], options].concat());
    assert_eq!(ran.status, 0, "{ran:?}");
    ran.doc()["digest"].as_str().unwrap().to_owned()
}

#[test]
#[cfg_attr(fabrewk_cell, ignore = "host: a terminal")]
fn req_ins_4_onboard_applies_the_plan_after_the_yes_and_the_words_in_spanish_and_english() {
    let cases = [
        ("es-MX", "unpublished", "sí", "Lo aplico yo.", "Un proyecto de prueba"),
        ("en", "published", "yes", "I apply it.", "A test project"),
    ];
    for (tag, mode, yes, words, purpose) in cases {
        let fx = product(&format!("onboard-{tag}"));
        let lang = &tag[..2];
        // A key given from the home is read as a shell reads it; Git signs with it, so the plan can be applied (F1F-12).
        std::fs::copy(fx.keys.join("ana.pub"), fx.home.join("ana.pub")).unwrap();
        std::fs::copy(fx.keys.join("ana"), fx.home.join("ana")).unwrap();
        fx.git(&["config", "user.signingkey", fx.home.join("ana.pub").to_str().unwrap()]);
        let mut lines = vec![tag, "adopt", mode];
        if mode == "unpublished" {
            // The warning's exits are offered, and keeping it unpublished is an answer.
            lines.push("unpublished");
        }
        lines.extend(["ana", "~/ana.pub", "claude", purpose, "", "", yes, words]);
        let ran = onboard(&fx, &lines);
        assert_eq!(ran.status, 0, "{ran:?}");
        // The questions in the language chosen; the whole plan, the first alambique included.
        let q = |k: &str| say(lang, &format!("onboard.{k}"), &[]);
        for k in ["mode", "publication", "alias", "key", "tools", "purpose", "audience", "excluded", "confirm", "words"]
        {
            assert!(ran.stdout.contains(&q(k)), "{tag} {k}: {}", ran.stdout);
        }
        assert!(ran.stdout.contains(&say(lang, "skeleton.opening", &[]).trim_end().to_owned()), "{}", ran.stdout);
        let warned = ran.stdout.matches(&say(lang, "warning.title", &[])).count();
        assert_eq!(warned, if mode == "unpublished" { 2 } else { 0 }, "{}", ran.stdout);
        let events = fx.events("project");
        let kinds: Vec<&str> = events.iter().map(|e| e["kind"].as_str().unwrap()).collect();
        assert_eq!(kinds, ["assessed", "publication-decided", "policy-adopted", "installed"]);
        assert_eq!(fx.events("alambique").len(), 1);
        assert_eq!(events[1]["payload"], json!({"mode": mode, "warningShown": mode == "unpublished"}));
        assert_eq!(events[1]["say"], json!({"text": words, "lang": tag}));
        let alambique = std::fs::read_to_string(fx.domain.join("ALAMBIQUE.md")).unwrap();
        assert!(alambique.contains(&format!("\n{purpose}\n")), "{alambique}");
        assert_eq!(alambique.matches(&say(lang, "skeleton.empty", &[])).count(), 2, "{alambique}");
        // The answers as given, the key's path from the home; and the installation verifies.
        let home_key = fx.home.join("ana.pub").to_str().unwrap().to_owned();
        let answers = json!({"mode": "adopt", "publication": mode, "alias": "ana", "key": home_key, "tool": ["claude"],
            "lang": tag, "purpose": purpose});
        assert_eq!(events[0]["payload"]["plan"]["answers"], answers);
        assert_eq!(fx.run(&["check"]).status, 0);
    }
}

#[test]
#[cfg_attr(fabrewk_cell, ignore = "host: a terminal")]
fn req_ins_4_onboard_reaches_the_digest_assess_gives_with_the_same_answers() {
    let fx = product("onboard-digest");
    let k = key(&fx);
    let expected = digest(&fx, &["--publication", "published", "--alias", "ana", "--key", &k, "--lang", "en"]);
    let ran = onboard(&fx, &["en", "adopt", "published", "ana", &k, "", "", "", "", "yes", "Mine."]);
    assert_eq!(ran.status, 0, "{ran:?}");
    assert_eq!(fx.events("project")[0]["payload"]["digest"], json!(expected));
    // Git signs with the key named: no command to set it up is shown.
    assert!(!ran.stdout.contains(&say("en", "onboard.sign", &[])), "{}", ran.stdout);
}

#[test]
#[cfg_attr(fabrewk_cell, ignore = "host: a terminal")]
fn req_ins_4_no_yes_no_words_or_the_end_of_input_applies_nothing() {
    let fx = product("onboard-no");
    let k = key(&fx);
    let before = fx.snapshot();
    let to = |more: &[&'static str]| -> Vec<String> {
        let mut v: Vec<String> =
            ["en", "adopt", "published", "ana", &k, "codex claude", "", "", ""].map(String::from).into();
        v.extend(more.iter().map(|s| s.to_string()));
        v
    };
    let cases: Vec<Vec<String>> = vec![
        vec![],
        vec!["".into()],
        vec!["fr".into()],
        vec!["en".into(), "".into()],
        vec!["en".into(), "administer".into()],
        vec!["en".into(), "adopt".into(), "public".into()],
        vec!["en".into(), "adopt".into(), "unpublished".into(), "".into()],
        vec!["en".into(), "adopt".into(), "published".into(), "ana".into(), "".into()],
        vec!["en".into(), "adopt".into(), "published".into(), "ana".into(), k.clone(), "cursor".into()],
        to(&[]),
        to(&[""]),
        to(&["no"]),
        to(&["y"]),
        to(&["yes please"]),
        // Another catalogue's yes is no yes in this one.
        to(&["sí"]),
        to(&["yes"]),
        to(&["yes", ""]),
    ];
    for lines in &cases {
        let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
        let ran = onboard(&fx, &lines);
        assert_eq!(ran.status, 0, "{lines:?}: {ran:?}");
        assert!(ran.stdout.trim_end().ends_with(&say("en", "onboard.stopped", &[])), "{lines:?}: {}", ran.stdout);
        assert_eq!(fx.snapshot(), before, "{lines:?}");
    }
    // In Spanish, both spellings are a yes, and the answer's case is no matter; `yes` is not.
    let es = |yes: &'static str| -> Vec<String> {
        let mut v: Vec<String> = ["es", "adopt", "published", "ana", &k, "", "", "", ""].map(String::from).into();
        v.extend([yes.to_owned(), String::new()]);
        v
    };
    for yes in ["yes", "sí", "SI"] {
        let lines = es(yes);
        let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
        let ran = onboard(&fx, &lines);
        let words = ran.stdout.contains(&say("es", "onboard.words", &[]));
        assert_eq!((ran.status, words), (0, yes != "yes"), "{yes}: {}", ran.stdout);
        assert!(ran.stdout.trim_end().ends_with(&say("es", "onboard.stopped", &[])), "{yes}: {}", ran.stdout);
        assert_eq!(fx.snapshot(), before, "{yes}");
    }
}

#[test]
#[cfg_attr(fabrewk_cell, ignore = "host: a terminal")]
fn req_ins_4_a_plan_that_cannot_be_applied_is_shown_and_no_yes_is_asked() {
    let fx = product("onboard-review");
    // Git does not sign with the key: its commands are shown at the key's question, and none is run.
    fx.git(&["config", "--unset", "user.signingkey"]);
    let k = key(&fx);
    let before = fx.snapshot();
    // While Git does not sign with it, an adoption's plan is not offered either: Git's commands change it (F1F-12).
    for (mode, why) in [("review", "cannot-review"), ("adopt", "cannot-sign")] {
        let ran = onboard(&fx, &["en", mode, "published", "ana", &k, "", "", "", "", "no"]);
        assert_eq!(ran.status, 0, "{ran:?}");
        let sign = ran.stdout.find(&say("en", "onboard.sign", &[])).expect(&ran.stdout);
        assert!(
            ran.stdout[sign..].contains(&format!("git config --worktree --replace-all user.signingkey '{k}'")),
            "{}",
            ran.stdout
        );
        assert!(sign < ran.stdout.find(&say("en", "onboard.tools", &[])).unwrap());
        assert!(ran.stdout.contains(&say("en", &format!("assess.{why}"), &[])), "{}", ran.stdout);
        let confirm = ran.stdout.contains(&say("en", "onboard.confirm", &[]));
        assert!(!confirm, "{}", ran.stdout);
        assert_eq!(fx.snapshot(), before);
    }
}

#[test]
#[cfg_attr(fabrewk_cell, ignore = "host: a terminal")]
fn req_ins_8_an_alambique_present_is_kept_and_its_questions_are_not_asked() {
    let fx = product("onboard-alambique");
    std::fs::create_dir_all(&fx.domain).unwrap();
    std::fs::write(fx.domain.join("ALAMBIQUE.md"), "# Ours\n").unwrap();
    fx.commit("alambique");
    let k = key(&fx);
    let ran = onboard(&fx, &["en", "adopt", "published", "ana", &k, "", "yes", "Mine."]);
    assert_eq!(ran.status, 0, "{ran:?}");
    for q in ["purpose", "audience", "excluded"] {
        assert!(!ran.stdout.contains(&say("en", &format!("onboard.{q}"), &[])), "{q}: {}", ran.stdout);
    }
    assert_eq!(std::fs::read_to_string(fx.domain.join("ALAMBIQUE.md")).unwrap(), "# Ours\n");
    assert_eq!(fx.events("project").len(), 4);
}

#[test]
#[cfg_attr(fabrewk_cell, ignore = "host: a terminal")]
fn onboard_s_refusals_are_assess_s_in_the_language_chosen_and_come_before_the_next_question() {
    let fx = product("onboard-refused");
    let k = key(&fx);
    let before = fx.snapshot();
    let ran = onboard(&fx, &["es", "adopt", "published", "Ana Pérez", &k, "", "", "", "", "sí", "Lo aplico."]);
    assert_eq!(ran.status, 1, "{ran:?}");
    let reason = say("es", "code.ALIAS_INVALID.reason", &[]);
    assert!(ran.stdout.contains(&format!("ALIAS_INVALID: {reason}")), "{}", ran.stdout);
    assert!(!ran.stdout.contains(&say("es", "onboard.tools", &[])), "{}", ran.stdout);
    assert_eq!(fx.snapshot(), before);
    // Outside a repository, the language is the only question.
    let outside = Fx {
        root: fx.keys.clone(),
        domain: fx.keys.join(".brewstillery"),
        home: fx.home.clone(),
        keys: fx.keys.clone(),
        path: None,
    };
    let ran = onboard(&outside, &["en", "adopt"]);
    std::mem::forget(outside);
    assert_eq!(ran.status, 1, "{ran:?}");
    assert!(ran.stdout.contains("NOT_A_REPOSITORY: ") && !ran.stdout.contains(&say("en", "onboard.mode", &[])));
}

#[test]
#[cfg_attr(fabrewk_cell, ignore = "host: a terminal")]
fn terminal_required_without_a_controlling_terminal_and_the_guide_inside_an_agent() {
    let fx = product("onboard-tty");
    let before = fx.snapshot();
    // A new session has no controlling terminal: `/dev/tty` cannot be opened. `onboard` takes no `--json` (D-097
    // point 2), so the code is asserted in the human output alone. Inside an agent, with no terminal either, it prints
    // what the agent follows (formula 1f point 4).
    let title = say("en", "guide.title", &[("version", env!("CARGO_PKG_VERSION"))]);
    for (env, code) in [(&[][..], Some("TERMINAL_REQUIRED")), (&[("CLAUDECODE", "1")][..], None)] {
        let mut c = Command::new("setsid");
        isolate(&mut c, &fx.home, None);
        c.envs(env.iter().copied()).current_dir(&fx.root).args(["-w", env!("CARGO_BIN_EXE_fabrewk"), "onboard"]);
        let out = c.stdin(Stdio::null()).output().unwrap();
        let (stdout, stderr) = (String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        match code {
            Some(code) => assert!(out.status.code() == Some(1) && stderr.starts_with(&format!("{code}: ")), "{stderr}"),
            None => assert!(out.status.code() == Some(0) && stdout.starts_with(&title), "{stdout}{stderr}"),
        }
        assert_eq!(fx.snapshot(), before);
    }
    let usage = fx.run(&["onboard", "--json"]);
    assert_eq!((usage.status, usage.doc()["schema"].clone()), (2, json!("fabrewk.usage/1")), "{usage:?}");
    // Inside an agent, with a terminal, nothing is asked: the guide is printed, and nothing is written.
    let ran = onboard_env(&fx, &["en"], &[("CLAUDECODE", std::ffi::OsStr::new("1"))]);
    assert!(ran.stdout.contains(&title), "{ran:?}");
    for lang in ["en", "es"] {
        assert!(!ran.stdout.contains(&say(lang, "onboard.language", &[])), "{ran:?}");
    }
    assert_eq!((ran.status, fx.snapshot() == before), (0, true), "{ran:?}");
}

#[test]
#[cfg_attr(fabrewk_cell, ignore = "host: a terminal")]
fn p10c_1_to_3_answers_are_kept_as_given_and_choices_are_taken_in_any_case() {
    let fx = product("onboard-given");
    let k = key(&fx);
    let before = fx.snapshot();
    // An alias with spaces is the answer given, which `assess` refuses as it refuses `--alias ' ana '` (P10C-1).
    let ran = onboard(&fx, &["en", "adopt", "published", " ana ", &k, "", "", "", "", "yes", "Mine."]);
    assert_eq!(ran.status, 1, "{ran:?}");
    assert!(ran.stdout.contains("ALIAS_INVALID: "), "{}", ran.stdout);
    assert_eq!(fx.snapshot(), before);
    // Words of spaces alone are words given, which `apply` refuses (`WORDS_MISSING`), with nothing written.
    let ran = onboard(&fx, &["en", "adopt", "published", "ana", &k, "", "", "", "", "yes", "   "]);
    assert!(ran.status == 1 && ran.stdout.contains("WORDS_MISSING: "), "{ran:?}");
    assert_eq!(fx.snapshot(), before);
    // A key's file name ending in a space is the path given (P10C-1): the plan shown is `assess`'s with that path.
    let spaced = format!("{k} ");
    std::fs::copy(&k, &spaced).unwrap();
    let base = ["--publication", "published", "--alias", "ana", "--lang", "en"];
    let expected = digest(&fx, &[&base[..], &["--key", &spaced]].concat());
    let ran = onboard(&fx, &["en", "adopt", "published", "ana", &spaced, "", "", "", "", "no"]);
    assert!(ran.status == 0 && ran.stdout.contains(&expected), "{ran:?}");
    assert_eq!(fx.snapshot(), before);
    // The tools in any case (P10C-3); an answer of spaces alone kept as given in the alambique (P10C-2); the plan
    // applied is the one `assess` gives with the same answers as options.
    let more = ["--key", &k, "--tool", "claude", "--tool", "codex", "--purpose", "   ", "--audience", "Us"];
    let expected = digest(&fx, &[&base[..], &more].concat());
    let lines = ["en", "ADOPT", " Published ", "ana", &k, "CLAUDE, Codex", "   ", "Us", "", "YES", "Mine."];
    let ran = onboard(&fx, &lines);
    assert_eq!(ran.status, 0, "{ran:?}");
    let assessed = &fx.events("project")[0]["payload"];
    assert_eq!(assessed["digest"], json!(expected));
    assert_eq!(assessed["plan"]["answers"]["tool"], json!(["claude", "codex"]));
    assert_eq!(assessed["plan"]["answers"]["purpose"], json!("   "));
    let alambique = std::fs::read_to_string(fx.domain.join("ALAMBIQUE.md")).unwrap();
    assert!(alambique.contains("\n   \n"), "{alambique}");
}

#[test]
#[cfg_attr(fabrewk_cell, ignore = "host: a terminal")]
fn p10c_5_to_8_a_line_s_characters_tools_trimmed_a_shell_s_tilde_and_no_json_before_onboard() {
    let fx = product("onboard-literal");
    let k = key(&fx);
    let before = fx.snapshot();
    // A carriage return typed literally (Ctrl-V Ctrl-M) is part of the answer (P10C-5): an alias holding one is refused.
    let alias = "ana\x16\r";
    let ran = onboard(&fx, &["en", "adopt", "published", alias, &k, "", "", "", "", "yes", "Mine."]);
    assert!(ran.status == 1 && ran.stdout.contains("ALIAS_INVALID: "), "{ran:?}");
    assert_eq!(fx.snapshot(), before);
    // `~//x` is the home, then `/x`, as a shell reads it (P10C-7): here no key, so no yes is asked.
    let ran = onboard(&fx, &["en", "adopt", "published", "ana", &format!("~/{k}"), "", "", "", "", "yes", "Mine."]);
    assert_eq!(ran.status, 0, "{ran:?}");
    assert!(!ran.stdout.contains(&say("en", "onboard.confirm", &[])), "{}", ran.stdout);
    assert_eq!(fx.snapshot(), before);
    // `--json` before the command is still an option `onboard` does not take (P10C-8).
    let usage = fx.run(&["--json", "onboard"]);
    assert_eq!((usage.status, usage.doc()["schema"].clone()), (2, json!("fabrewk.usage/1")), "{usage:?}");
    // The tools trimmed of any white space (P10C-6); the purpose keeps its carriage return (P10C-5).
    let lines = ["en", "adopt", "published", "ana", &k, "\tCLAUDE\u{a0}", "Purpose\x16\r", "", "", "yes", "Mine."];
    let ran = onboard(&fx, &lines);
    assert_eq!(ran.status, 0, "{ran:?}");
    let answers = &fx.events("project")[0]["payload"]["plan"]["answers"];
    assert_eq!((answers["tool"].clone(), answers["purpose"].clone()), (json!(["claude"]), json!("Purpose\r")));
}

/// As [`DRIVE`], in stages: each `[typed, until]` is typed, then the terminal is read until it shows `until`, and the
/// digest of every file under the directories named is taken there; the first digest is taken before the start.
const STAGED: &str = r#"
import hashlib, json, os, pty, sys
given = json.loads(sys.stdin.read())
def tree():
    h = hashlib.sha256()
    for top in given["dirs"]:
        for d, dirs, files in sorted(os.walk(top)):
            dirs.sort()
            for f in sorted(files):
                p = os.path.join(d, f)
                h.update(p.encode() + b"\0")
                h.update(os.readlink(p).encode() if os.path.islink(p) else open(p, "rb").read())
    return h.hexdigest()
digests = [tree()]
pid, fd = pty.fork()
if pid == 0:
    os.execv(sys.argv[1], sys.argv[1:])
out = b""
for typed, until in given["stages"]:
    os.write(fd, typed.encode())
    while until is not None and until.encode() not in out:
        out += os.read(fd, 65536)
    if until is not None:
        digests.append(tree())
os.write(fd, b"\x04")
while True:
    try:
        chunk = os.read(fd, 65536)
    except OSError:
        break
    if not chunk:
        break
    out += chunk
_, status = os.waitpid(pid, 0)
print(json.dumps({"digests": digests, "after": tree(), "status": os.waitstatus_to_exitcode(status)}))
"#;

#[test]
#[cfg_attr(fabrewk_cell, ignore = "host: a terminal")]
fn p10c_11_nothing_is_written_while_the_yes_and_the_words_are_awaited() {
    let fx = product("onboard-staged");
    let k = key(&fx);
    let (confirm, words) = (say("es", "onboard.confirm", &[]), say("es", "onboard.words", &[]));
    let first = format!("es\nadopt\npublished\nana\n{k}\n\n\n\n\n");
    let stages = json!([[first, confirm], ["sí\n", words], ["Lo aplico.\n", null]]);
    let given = json!({"dirs": [fx.root, fx.home], "stages": stages});
    let mut c = Command::new("python3");
    isolate(&mut c, &fx.home, None);
    c.current_dir(&fx.root).args(["-I", "-c", STAGED, env!("CARGO_BIN_EXE_fabrewk"), "onboard"]);
    let mut child = c.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(given.to_string().as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    let doc: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let d = &doc["digests"];
    // Unchanged while the plan waits for the yes, and while the yes waits for the words; written after them.
    assert!(d[0].is_string() && d[1] == d[0] && d[2] == d[0], "{doc}");
    assert!(doc["status"] == 0 && doc["after"] != d[0], "{doc}");
    assert_eq!(fx.events("project").len(), 4);
}

#[test]
#[cfg_attr(fabrewk_cell, ignore = "host: a terminal")]
fn p10c_9_10_input_ended_inside_an_answer_applies_nothing_and_help_takes_no_json_before_it() {
    let fx = product("onboard-partial");
    let k = key(&fx);
    let before = fx.snapshot();
    // The words typed without their line's end, then the end of input: two of them, the first releasing the text.
    let typed = format!("en\nadopt\npublished\nana\n{k}\n\n\n\n\nyes\nMine.\x04");
    let ran = onboard_typed(&fx, &typed, &[]);
    assert_eq!(ran.status, 0, "{ran:?}");
    assert!(ran.stdout.trim_end().ends_with(&say("en", "onboard.stopped", &[])), "{}", ran.stdout);
    assert_eq!(fx.snapshot(), before);
    for args in [&["--json", "onboard", "--help"][..], &["onboard", "--json", "--help"]] {
        let usage = fx.run(args);
        assert_eq!((usage.status, usage.doc()["schema"].clone()), (2, json!("fabrewk.usage/1")), "{args:?}");
    }
}

#[test]
#[cfg_attr(fabrewk_cell, ignore = "host: a terminal")]
fn p10c_12_a_home_that_is_not_utf_8_is_not_read_for_another() {
    use std::os::unix::ffi::OsStringExt;
    let fx = product("onboard-home");
    let k = key(&fx);
    // The home's name ends in a byte that is not UTF-8; a directory beside it ends in the character that replaces it.
    let mut name = fx.home.clone().into_os_string().into_vec();
    name.push(0xff);
    let home = std::path::PathBuf::from(std::ffi::OsString::from_vec(name));
    let lossy = std::path::PathBuf::from(home.to_string_lossy().into_owned());
    for (dir, from) in [(&home, fx.keys.join("stranger.pub")), (&lossy, std::path::PathBuf::from(&k))] {
        std::fs::create_dir_all(dir).unwrap();
        std::fs::copy(from, dir.join("ana.pub")).unwrap();
    }
    fx.git(&["config", "user.signingkey", lossy.join("ana.pub").to_str().unwrap()]);
    let before = fx.snapshot();
    let ran = onboard_env(
        &fx,
        &["en", "adopt", "published", "ana", "~/ana.pub", "", "", "", "", "yes", "Mine."],
        &[("HOME", home.as_os_str())],
    );
    // The answer is kept as given, which names no key here: no yes is asked, and nothing is written.
    assert_eq!(ran.status, 0, "{ran:?}");
    assert!(!ran.stdout.contains(&say("en", "onboard.confirm", &[])), "{}", ran.stdout);
    assert!(!ran.stdout.contains(lossy.to_str().unwrap()), "{}", ran.stdout);
    assert_eq!(fx.snapshot(), before);
}

#[test]
#[cfg_attr(fabrewk_cell, ignore = "host: a terminal")]
fn p10c_13_the_plan_shown_holds_every_character_the_alambique_will() {
    let fx = product("onboard-preview");
    let k = key(&fx);
    let ran = onboard(&fx, &["en", "adopt", "published", "ana", &k, "", "Purpose\x16\r", "", "", "no"]);
    assert_eq!(ran.status, 0, "{ran:?}");
    // In the alambique's lines, as the plan shows its content, the carriage return is shown, not lost.
    assert!(ran.stdout.contains("\n      Purpose\\u000d\n"), "{}", ran.stdout);
}

#[test]
#[cfg_attr(fabrewk_cell, ignore = "host: a terminal")]
fn a_language_without_a_catalogue_or_no_tag_and_a_line_that_is_not_utf_8_ask_nothing_more() {
    let fx = product("onboard-language");
    let before = fx.snapshot();
    for bad in ["fr", "en-", "e"] {
        let ran = onboard(&fx, &[bad, "adopt"]);
        assert_eq!(ran.status, 0, "{bad}: {ran:?}");
        assert!(!ran.stdout.contains(&say("en", "onboard.mode", &[])), "{bad}: {}", ran.stdout);
    }
    let mut c = Command::new("python3");
    isolate(&mut c, &fx.home, None);
    c.current_dir(&fx.root).args(["-I", "-c", DRIVE, env!("CARGO_BIN_EXE_fabrewk"), "onboard"]);
    let mut child = c.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(b"en\nadopt\n\xff\n").unwrap();
    let out = child.wait_with_output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
    assert_eq!(out.status.code(), Some(0), "{text}");
    assert!(text.trim_end().ends_with(&say("en", "onboard.stopped", &[])), "{text}");
    assert!(!text.contains(&say("en", "onboard.alias", &[])), "{text}");
    assert_eq!(fx.snapshot(), before);
}

/// The words each shell gives `git` when it runs `command`, `git` being a function that prints them.
fn git_words(shell: &str, command: &str) -> Vec<String> {
    let script = match shell {
        "fish" => format!("function git; for a in $argv; printf '%s\\0' $a; end; end; {command}"),
        _ => format!("git() {{ for a; do printf '%s\\0' \"$a\"; done; }}; {command}"),
    };
    let flag = if shell == "fish" { "--no-config" } else { "-e" };
    let out = Command::new(shell).args([flag, "-c", &script]).output().unwrap();
    assert!(out.status.success(), "{shell}: {command}");
    String::from_utf8(out.stdout).unwrap().split('\0').filter(|a| !a.is_empty()).map(str::to_owned).collect()
}

/// Formula 1f point 1 in the interview (F1F-10, F1F-11, F1F-12): the Git commands it shows to sign with the key paste
/// as they are, in fish and in a POSIX shell, and give Git the path typed; at a path holding a tab, none is printed and
/// it says why; and, while Git does not sign with the key, the plan is not offered to apply.
#[test]
#[cfg_attr(fabrewk_cell, ignore = "host: a terminal")]
fn formula_1f_1_the_interview_s_git_commands_paste_as_they_are() {
    let fx = product("onboard-git-commands");
    let before = fx.snapshot();
    let other = fx.keys.join("stranger.pub").to_str().unwrap().to_owned();
    let ran = onboard(&fx, &["en", "adopt", "published", "ana", &other, "", "", "", ""]);
    assert_eq!(ran.status, 0, "{ran:?}");
    let lines: Vec<&str> = ran.stdout.lines().map(str::trim).filter(|l| l.starts_with("git ")).collect();
    assert!(
        lines.iter().any(|l| l.starts_with("git config --worktree --replace-all user.signingkey ")),
        "{}",
        ran.stdout
    );
    for line in lines {
        let words = git_words("fish", line);
        assert_eq!(words, git_words("dash", line), "{line}");
        if words[3] == "user.signingkey" {
            assert_eq!(
                (words[1].as_str(), words[2].as_str(), words[4].as_str()),
                ("--worktree", "--replace-all", other.as_str()),
                "{line}"
            );
        }
    }
    assert!(ran.stdout.contains(&say("en", "assess.cannot-sign", &[])), "{}", ran.stdout);
    assert!(!ran.stdout.contains(&say("en", "onboard.confirm", &[])), "{}", ran.stdout);
    // A path a shell quotes apart: one command for each shell, each under its label, which is the shell it is run in
    // (F1F-10).
    let quoted = fx.keys.join("o'k.pub");
    std::fs::copy(&other, &quoted).unwrap();
    let ran = onboard(&fx, &["en", "adopt", "published", "ana", quoted.to_str().unwrap(), "", "", "", ""]);
    let lines: Vec<&str> = ran.stdout.lines().map(str::trim).collect();
    let mut shells = Vec::new();
    for (i, line) in
        lines.iter().enumerate().filter(|(_, l)| l.starts_with("git config --worktree --replace-all user.signingkey"))
    {
        let shell = match lines[i - 1] {
            l if l == format!("{}:", say("en", "assess.shell-fish", &[])) => "fish",
            l if l == format!("{}:", say("en", "assess.shell-posix", &[])) => "dash",
            l => panic!("no shell's label above {line}: {l}"),
        };
        assert_eq!(git_words(shell, line)[4], quoted.to_str().unwrap(), "{shell}: {line}");
        shells.push(shell);
    }
    // Where the key is asked, and again in the plan's next steps.
    assert!(!shells.is_empty() && shells.chunks(2).all(|c| c == ["fish", "dash"]), "{shells:?}: {}", ran.stdout);
    std::fs::remove_file(&quoted).unwrap();
    let tabbed = fx.keys.join("a\tb.pub");
    std::fs::copy(&other, &tabbed).unwrap();
    let ran = onboard(&fx, &["en", "adopt", "published", "ana", tabbed.to_str().unwrap(), "", "", "", ""]);
    assert!(!ran.stdout.contains("git config --worktree --replace-all user.signingkey"), "{}", ran.stdout);
    assert!(ran.stdout.contains(&say("en", "assess.unpastable", &[])), "{}", ran.stdout);
    std::fs::remove_file(&tabbed).unwrap();
    assert_eq!(fx.snapshot(), before);
}
