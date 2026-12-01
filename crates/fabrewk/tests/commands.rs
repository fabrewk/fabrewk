//! The formula's subphase 1f through the built binary (FORMULA.md, "1f. Commands for agents and people"): every
//! command a person is shown pastes as it is in sh and in fish (point 1); the reading commands' compact form, its
//! fields and its size against `--json` (point 2); help that says what each person's move does with their words
//! (point 3); the guide `onboard` prints inside an agent (point 4; the READMEs are held by the script's tests); a
//! proposal recorded from the chat and approved with no fermento (point 5); and the answer naming each idea whose
//! proposals are all decided as one to delete (point 6). Every refusal asserts that nothing was written.

mod common;

use common::*;
use fabrewk_core::cli::{self, CATALOGUES, COMMANDS, Parsed};
use serde_json::{Value, json};
use std::fs;
use std::process::Command;

const SAY: &str = "Lo apruebo: es lo que pedí.";
const AGENT: &str = r#"{"tool": "claude-code", "provider": "anthropic", "model": "claude-opus-5-5"}"#;

fn ok(ran: &Ran) {
    assert_eq!(ran.status, 0, "{ran:?}");
}

/// The program and the arguments each shell gives it when it runs `command`, `fabrewk` and `git` being functions that
/// print them: a redirection, a glob or an expansion the command holds shows as a failure or as other words.
fn argv(shell: &str, command: &str) -> Vec<String> {
    let script = match shell {
        "fish" => format!(
            "function fabrewk; printf 'fabrewk\\0'; for a in $argv; printf '%s\\0' $a; end; end; \
             function git; printf 'git\\0'; for a in $argv; printf '%s\\0' $a; end; end; {command}"
        ),
        _ => format!(
            "fabrewk() {{ printf 'fabrewk\\0'; for a; do printf '%s\\0' \"$a\"; done; }}; \
             git() {{ printf 'git\\0'; for a; do printf '%s\\0' \"$a\"; done; }}; {command}"
        ),
    };
    let flag = if shell == "fish" { "--no-config" } else { "-e" };
    let dir = tmp("commands-argv");
    let out = Command::new(shell)
        .args([flag, "-c", &script])
        .current_dir(&dir)
        .output()
        .unwrap_or_else(|_| panic!("{shell} is needed"));
    assert!(out.status.success(), "{shell}: {command}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap().split('\0').filter(|a| !a.is_empty()).map(str::to_owned).collect()
}

/// Holds `command`, printed for `shell` (`any`, `fish` or `posix`), to formula 1f point 1: no placeholder, and the
/// words each shell gives are the ones the declaration accepts, the same in both when it serves both.
fn pastes(command: &str, shell: &str) {
    let shells: &[&str] = match shell {
        "fish" => &["fish"],
        "posix" => &["dash", "bash"],
        _ => &["fish", "dash", "bash"],
    };
    let words: Vec<Vec<String>> = shells.iter().map(|s| argv(s, command)).collect();
    assert!(words.windows(2).all(|w| w[0] == w[1]), "the shells read {command} apart: {words:?}");
    // An unquoted `<…>` would have been a redirection the shell refused; none is left as a word either.
    let placeholder = |w: &String| {
        let named = |rest: &str| {
            rest.find('>').is_some_and(|e| rest[..e].chars().all(|c| c.is_alphanumeric() || " -_".contains(c)))
        };
        w.contains('…') || w.match_indices('<').any(|(i, _)| named(&w[i + 1..]))
    };
    assert!(!words[0].iter().any(placeholder), "a placeholder in {command}");
    if words[0][0] == "fabrewk" {
        let parsed = cli::parse(words[0][1..].iter().map(std::ffi::OsString::from));
        assert!(matches!(parsed, Ok(Parsed::Run { .. }) | Ok(Parsed::Help(_))), "the declaration refuses {command}");
    }
}

/// The commands a human output shows a person: each line that, trimmed, starts with `fabrewk ` or `git `, with the
/// shell the line above names when it names one (`In fish:`, in any catalogue), else `human` (F1F-10).
fn shown(text: &str) -> Vec<(String, String)> {
    let label = |l: &str, shell: &str| {
        CATALOGUES.iter().any(|(lang, _)| l == format!("{}:", cli::say(lang, &format!("assess.shell-{shell}"), &[])))
    };
    let mut out = Vec::new();
    let mut shell = "human";
    for l in text.lines().map(str::trim) {
        if l.starts_with("fabrewk ") || l.starts_with("git ") {
            out.push((l.to_owned(), shell.to_owned()));
        }
        shell = ["fish", "posix"].into_iter().find(|s| label(l, s)).unwrap_or("human");
    }
    out
}

/// The commands a document lists: its `next`, `run` and `apply` fields, at any depth, each with its shell.
fn listed(v: &Value, out: &mut Vec<(String, String)>) {
    match v {
        Value::Object(o) => {
            for (k, x) in o {
                match (k.as_str(), x) {
                    ("run", Value::String(c)) => out.push((c.clone(), "any".into())),
                    ("run", Value::Array(a)) => {
                        out.extend(a.iter().filter_map(Value::as_str).map(|c| (c.to_owned(), "any".to_owned())))
                    }
                    ("next", Value::Array(a)) => {
                        out.extend(a.iter().filter_map(Value::as_str).map(|c| (c.to_owned(), "any".to_owned())));
                        a.iter().filter(|x| !x.is_string()).for_each(|x| listed(x, out));
                    }
                    ("command", Value::String(c)) => {
                        out.push((c.clone(), o["shell"].as_str().unwrap_or("any").to_owned()))
                    }
                    _ => listed(x, out),
                }
            }
        }
        Value::Array(a) => a.iter().for_each(|x| listed(x, out)),
        _ => {}
    }
}

/// A rules edit adding `R<n>` to the rules as they stand in `fx`'s record: one a maestro can approve.
fn rules_edit(fx: &Fx, n: u64, text: &str) -> Value {
    let record = fabrewk_core::record::replay(&fx.domain, &fabrewk_core::identity::PolicyVerifier).unwrap();
    let rules = fabrewk_core::alambique::rules(&record);
    let units = vec![json!({"kind": "rule", "n": n, "text": text})];
    let result = fabrewk_core::alambique::apply_rules(&rules, &units).unwrap();
    json!({"target": "rules", "base": fabrewk_core::alambique::rules_digest(&rules), "units": units, "keys": [],
           "result": fabrewk_core::alambique::rules_digest(&result)})
}

/// The file of an edit `alias` asked for in the chat with `words`, written outside the repository as `name`.
fn chat(fx: &Fx, name: &str, alias: &str, words: &str, edit: Value) -> String {
    let doc = json!({"agent": serde_json::from_str::<Value>(AGENT).unwrap(),
                     "asked": {"alias": alias, "text": words, "lang": "es-MX"}, "edit": edit});
    let path = fx.root.parent().unwrap().join(name);
    fs::write(&path, serde_json::to_vec(&doc).unwrap()).unwrap();
    path.to_str().unwrap().to_owned()
}

/// The answer to `xel`'s fermento: each numbered idea, with `edits` by number, written outside the domain.
fn answer(fx: &Fx, edits: &[(u32, Value)]) -> String {
    let (text, parts) = fabrewk_core::fermento::open(&fx.domain, "xel", "es").unwrap();
    let rows: Vec<Value> = ideas_in(parts.input(&text))
        .iter()
        .map(|p| {
            let rec = json!({"point": format!("About {}", p.number), "clarify": "Say it.", "destination": "rules"});
            let mut row = json!({"idea": p.text, "recommendation": rec});
            if let Some((_, e)) = edits.iter().find(|(n, _)| *n == p.number) {
                row["edit"] = e.clone();
            }
            row
        })
        .collect();
    let doc = json!({"agent": serde_json::from_str::<Value>(AGENT).unwrap(), "ideas": rows});
    fs::write(fx.root.join("answer.json"), serde_json::to_vec(&doc).unwrap()).unwrap();
    "answer.json".to_owned()
}

fn fermento_text(fx: &Fx) -> String {
    fs::read_to_string(fx.domain.join("xel/fermento.md")).unwrap()
}

/// The part of the answer under the idea titled `about`, up to the next idea or proposal.
fn under<'a>(zone: &'a str, about: &str) -> &'a str {
    let at = zone.find(&format!(". {about}**")).unwrap_or_else(|| panic!("{about} in {zone}"));
    let rest = &zone[at..];
    &rest[..rest[3..].find("\n**").map_or(rest.len(), |n| n + 3)]
}

#[test]
#[cfg_attr(fabrewk_cell, ignore = "host: nested confinement")]
fn formula_1f_1_every_command_printed_pastes_as_it_is_in_sh_and_in_fish() {
    // What an installation prints: the plan's `apply`, with values each shell would split, expand or unquote, and Git's
    // commands to sign; no place for the words, which `apply` asks on the terminal.
    let fx = product("commands-paste-install");
    let mut printed: Vec<(String, String)> = Vec::new();
    // With a key Git does not sign with yet, the plan gives Git's commands to set it up, and no apply until it is
    // assessed again (F1F-12); with one it signs with, the apply command, for each shell when they differ.
    for (who, more) in [
        ("stranger", &["--purpose", "A $HOME `x` * ; | & > < \"q\" {a,b} ~ # !"][..]),
        ("ana", &["--purpose", "A $HOME `x` * ; | & > < \"q\" {a,b} ~ # !"][..]),
        ("ana", &["--audience", "it's \\'"]),
    ] {
        let key = fx.keys.join(format!("{who}.pub")).to_str().unwrap().to_owned();
        let args = [&["assess", "--alias", "ana", "--key", &key, "--publication", "published"][..], more].concat();
        let doc = fx.run(&[&args[..], &["--json"]].concat()).doc();
        assert_eq!(doc["apply"].as_array().unwrap().is_empty(), who == "stranger", "{doc}");
        listed(&doc, &mut printed);
        // The human output prints the document's commands as they are, each under its shell's label when it serves
        // one: none differs from what the plan binds.
        let human = fx.run(&args).stdout;
        assert_eq!(human.contains(&cli::say("en", "assess.cannot-sign", &[])), who == "stranger", "{human}");
        for c in doc["apply"].as_array().unwrap().iter().chain(doc["plan"]["next"].as_array().unwrap()) {
            let Some(command) = c["command"].as_str() else { continue };
            let label = match c["shell"].as_str().unwrap() {
                "any" => String::new(),
                shell => format!("  {}:\n", cli::say("en", &format!("assess.shell-{shell}"), &[])),
            };
            assert!(human.contains(&format!("{label}  {command}\n")), "{label}{command} in {human}");
        }
        printed.extend(shown(&human));
    }
    // Followed as printed, Git's commands and then the new plan's apply apply it (F1F-12).
    let fx2 = product("commands-paste-follow");
    let key = fx2.keys.join("stranger.pub").to_str().unwrap().to_owned();
    let args = ["assess", "--alias", "ana", "--key", &key, "--publication", "published", "--json"];
    for c in fx2.run(&args).doc()["plan"]["next"].as_array().unwrap().iter().filter_map(|c| c["command"].as_str()) {
        fx2.program("sh", &["-c", c]);
    }
    let doc = fx2.run(&args).doc();
    let words = argv("dash", doc["apply"][0]["command"].as_str().unwrap());
    let words: Vec<&str> = words[1..].iter().map(String::as_str).collect();
    ok(&fx2.run(&[&words[..], &["--say", "Lo decido."]].concat()));
    // A value a terminal does not show as it is (a tab) gives no command to paste, but says why (F1F-1), Git's to sign
    // with a key at such a path included (F1F-11).
    let key = fx.keys.join("ana.pub").to_str().unwrap().to_owned();
    let args = ["assess", "--alias", "ana", "--key", &key, "--publication", "published", "--purpose", "A\tB"];
    let human = fx.run(&args).stdout;
    assert!(!human.contains("fabrewk apply") && human.contains(&cli::say("en", "assess.cannot-paste", &[])), "{human}");
    let tabbed = fx.keys.join("a\tb.pub");
    fs::copy(fx.keys.join("stranger.pub"), &tabbed).unwrap();
    let args = ["assess", "--alias", "ana", "--key", tabbed.to_str().unwrap(), "--publication", "published"];
    let human = fx.run(&args).stdout;
    assert!(
        !human.contains("git config --worktree --replace-all user.signingkey")
            && human.contains(&cli::say("en", "assess.unpastable", &[])),
        "{human}"
    );
    // What `apply` leaves to commit in a mode that commits no entry file, by hand and as a document.
    for json in [false, true] {
        let (fx, options) = Fx::installable(&format!("commands-paste-apply-{json}"), "own-repository", None);
        let mut ran = fx.apply(&options, &[]);
        if !json {
            let (fx, options) = Fx::installable("commands-paste-apply-human", "own-repository", None);
            let opts: Vec<&str> = options.iter().map(String::as_str).collect();
            let digest =
                fx.run(&[&["assess", "--json"][..], &opts].concat()).doc()["digest"].as_str().unwrap().to_owned();
            ran = fx.run(&[&["apply", &digest][..], &opts, &["--say", "Lo decido."]].concat());
            printed.extend(shown(&ran.stdout));
        } else {
            listed(&ran.doc(), &mut printed);
        }
        ok(&ran);
    }
    // What an installed project prints: status and a subject's next steps, a sweep's answer with its proposals, a
    // proposal asked in the chat, the views, refusals and usage errors, and the guide inside an agent.
    let fx = Fx::new("commands-paste", "published");
    let (stage, task) = fx.stage_and_task();
    let ran = fx.run(&["sweep", "xel", "--answer", &answer(&fx, &[(1, rules_edit(&fx, 1, "One."))]), "--json"]);
    ok(&ran);
    let file = chat(&fx, "chat.json", "xel", "Agrega la regla dos.", rules_edit(&fx, 2, "Two."));
    let mut runs: Vec<Vec<&str>> = vec![
        vec!["status"],
        vec!["status", &stage],
        vec!["status", &task],
        vec!["check"],
        vec!["config"],
        vec!["propose", &file],
        vec!["status", "t-00000000"],
        vec!["approve", "p-00000000", "--say", SAY],
        vec!["nosuch-flag", "--x"],
        vec!["status", "--x"],
    ];
    runs.push(vec!["sweep", "xel"]);
    for args in &runs {
        let human = fx.run(args);
        printed.extend(shown(&human.all()));
        let doc = fx.run(&[&args[..], &["--json"]].concat());
        if doc.stdout.starts_with('{') {
            listed(&doc.doc(), &mut printed);
        }
    }
    printed.extend(shown(&fermento_text(&fx)).into_iter().map(|(c, _)| (c, "fermento".into())));
    let status = fs::read_to_string(fx.domain.join("STATUS.md")).unwrap();
    for code in status.split('`').skip(1).step_by(2).filter(|c| c.starts_with("fabrewk ")) {
        printed.push((code.to_owned(), "view".into()));
    }
    printed.extend(
        shown(&fx.run_env(&["onboard"], &[("CLAUDECODE", "1")]).stdout).into_iter().map(|(c, _)| (c, "guide".into())),
    );
    // Every command of the catalogue's run fields, in every language.
    for (_, text) in CATALOGUES {
        printed.extend(
            cli::messages(text).into_iter().filter(|(k, _)| k.ends_with(".run")).map(|(_, v)| (v, "run".into())),
        );
    }
    // A verified task's status gives the acceptance it binds, `accept <task> --seen <digest>` (F1F-10).
    let built = Fx::builder(
        "commands-paste-verified",
        "published",
        &format!("mkdir -p src && printf 'new\\n' > src/new.txt\n{SUCCESS}"),
    );
    let id = verified_task(&built, json!({}), json!({}));
    printed.extend(shown(&built.run(&["status", &id]).stdout));
    listed(&built.run(&["status", &id, "--json"]).doc(), &mut printed);
    let kinds: std::collections::BTreeSet<&str> = printed.iter().map(|(_, k)| k.as_str()).collect();
    for kind in ["any", "human", "fermento", "view", "guide", "run"] {
        assert!(kinds.contains(kind), "no command of {kind} in {printed:?}");
    }
    for want in [
        "fabrewk accept t-",
        "fabrewk approve p-",
        "fabrewk authorize t-",
        "fabrewk apply ",
        "git config --worktree --replace-all user.signingkey",
        "git add -f -- ",
    ] {
        assert!(printed.iter().any(|(c, _)| c.starts_with(want)), "{want} in {printed:?}");
    }
    printed.sort();
    printed.dedup();
    for (command, shell) in &printed {
        // A human output prints a command for one shell under that shell's label; the document says which.
        let shell = match shell.as_str() {
            "fish" | "posix" => shell.as_str(),
            _ if printed.iter().any(|(c, s)| c == command && (s == "fish" || s == "posix")) => continue,
            _ => "any",
        };
        pastes(command, shell);
    }
}

/// A compact field's values, as its form says to read them: items joined by commas, each bare or a JSON string; a
/// field that is not one value or a list of them panics.
fn items(field: &str) -> Vec<String> {
    let (mut out, mut rest) = (Vec::new(), field);
    loop {
        if rest.starts_with('"') {
            let mut it = serde_json::Deserializer::from_str(rest).into_iter::<String>();
            out.push(it.next().unwrap().unwrap_or_else(|e| panic!("{field}: {e}")));
            rest = &rest[it.byte_offset()..];
        } else {
            // A bare item may hold a quote past its first character (F1F-20).
            let end = rest.find(',').unwrap_or(rest.len());
            out.push(rest[..end].to_owned());
            rest = &rest[end..];
        }
        match rest.strip_prefix(',') {
            Some(more) => rest = more,
            None if rest.is_empty() => return out,
            None => panic!("{field}: {rest}"),
        }
    }
}

#[test]
fn formula_1f_2_each_reading_command_gives_a_compact_form_with_stable_fields_smaller_than_its_json() {
    // A list whose item holds a comma, which the item's quotes keep whole.
    let fx = Fx::new_with("commands-compact", "published", "\n[gate]\nprotectedPaths = [\"a,b\", \"z\"]\n");
    let (stage, task) = fx.stage_and_task();
    let layouts = fabrewk_core::cli::COMPACT_LAYOUTS;
    let line = fx
        .run(&["config", "--compact"])
        .stdout
        .lines()
        .find(|l| l.starts_with("value\tgate.protectedPaths\t"))
        .unwrap()
        .to_owned();
    assert_eq!(items(line.rsplit('\t').next().unwrap()), ["a,b", "z"], "{line}");
    let mut sizes = Vec::new();
    for args in [
        vec!["status"],
        vec!["status", &stage],
        vec!["status", &task],
        vec!["config"],
        vec!["config", "project.name"],
        vec!["check"],
        vec!["status", "t-00000000"],
        vec!["config", "no.such"],
        vec!["assess", "--alias", "ana", "--key", "nowhere.pub", "--publication", "published"],
    ] {
        let json = fx.run(&[&args[..], &["--json"]].concat());
        let compact = fx.run(&[&args[..], &["--compact"]].concat());
        assert_eq!(json.status, compact.status, "{args:?}");
        // On standard output, as `--json` gives it, refusals included.
        assert!(compact.stderr.is_empty(), "{args:?}: {compact:?}");
        let doc = json.doc();
        let schema = doc["schema"].as_str().unwrap();
        let lines: Vec<&str> = compact.stdout.lines().collect();
        assert_eq!(lines[0], schema, "{args:?}");
        let (_, layout) = layouts.iter().find(|(s, _)| *s == schema).unwrap_or_else(|| panic!("{schema}"));
        for line in &lines[1..] {
            let fields: Vec<&str> = line.split('\t').collect();
            let (_, _, names) = layout.iter().find(|(t, _, _)| *t == fields[0]).unwrap_or_else(|| panic!("{line}"));
            assert_eq!(fields.len(), names.len() + 1, "{schema}: {line}");
            for f in &fields[1..] {
                assert!(!f.is_empty() && !f.chars().any(char::is_control), "{schema}: {line}");
                // A field reads as one value, or as a list of them (F1F-13).
                assert!(!items(f).is_empty(), "{schema}: {f}");
            }
        }
        assert!(
            compact.stdout.len() < json.stdout.len(),
            "{args:?}: {} of {}",
            compact.stdout.len(),
            json.stdout.len()
        );
        sizes.push(format!(
            "{} {}: compact {} bytes, --json {} bytes",
            schema,
            args.join(" "),
            compact.stdout.len(),
            json.stdout.len()
        ));
    }
    // The fields hold the document's values: the next steps, the stage's tasks, the digest `authorize` takes.
    let doc = fx.run(&["status", &task, "--json"]).doc();
    let compact = fx.run(&["status", &task, "--compact"]).stdout;
    assert!(compact.contains(&format!("\nshown\t{}\n", doc["shown"]["digest"].as_str().unwrap())), "{compact}");
    for n in doc["next"].as_array().unwrap() {
        assert!(compact.contains(&format!("\nnext\t{}\n", n.as_str().unwrap())), "{compact}");
    }
    let compact = fx.run(&["status", "--compact"]).stdout;
    assert!(compact.contains(&format!("\nstage\t{stage}\tproposed\t{task}\n")), "{compact}");
    assert!(compact.contains(&format!("\ntask\t{task}\tproposed\n")), "{compact}");
    // A character a reader may break a line at is escaped, in a quoted field as in a bare one (F1F-2).
    let odd = fx.run(&["status", "--compact", "x\u{7f}y\u{85}z\u{2028}w"]);
    assert!(odd.stdout.starts_with("fabrewk.usage/1\nusage\t") && odd.stdout.lines().count() == 2, "{odd:?}");
    assert!(!odd.stdout.contains(['\u{7f}', '\u{85}', '\u{2028}']) && odd.stdout.contains("\\u007f"), "{odd:?}");
    // A word after `--` is an argument, never the other form (F1F-3).
    let after = fx.run(&["status", "--compact", "--", "--json"]);
    assert!(after.status == 2 && after.stdout.starts_with("fabrewk.usage/1\n"), "{after:?}");
    // An applicable plan's apply command, a quoted value in it, is one field that reads as the document's (F1F-20).
    let product = product("commands-compact-assess");
    let key = product.keys.join("ana.pub").to_str().unwrap().to_owned();
    let args =
        ["assess", "--alias", "ana", "--key", &key, "--publication", "published", "--purpose", "A \"quoted\" term"];
    let doc = product.run(&[&args[..], &["--json"]].concat()).doc();
    let compact = product.run(&[&args[..], &["--compact"]].concat()).stdout;
    let line = compact.lines().find(|l| l.starts_with("apply\t")).unwrap_or_else(|| panic!("{compact}"));
    let fields: Vec<&str> = line.split('\t').collect();
    assert_eq!(items(fields[2]), [doc["apply"][0]["command"].as_str().unwrap()], "{line}");
    // The two forms are one or the other.
    let both = fx.run(&["status", "--json", "--compact"]);
    assert_eq!((both.status, both.doc()["schema"].clone()), (2, json!("fabrewk.usage/1")), "{both:?}");
    // A write command has no compact form.
    assert_eq!(fx.run(&["propose", "x.json", "--compact"]).status, 2);
    eprintln!("{}", sizes.join("\n"));
}

#[test]
fn formula_1f_3_help_says_what_each_person_s_move_does_and_what_its_words_are_for() {
    // Every move that takes a person's words, the interview's too (F1F-9).
    let moves: Vec<_> = COMMANDS.iter().filter(|c| c.flags.contains(&"say") || c.name == "onboard").collect();
    let names: Vec<&str> = moves.iter().map(|c| c.name).collect();
    for name in
        ["apply", "onboard", "adopt", "approve", "discard", "audit", "authorize", "accept", "reject", "run", "close"]
    {
        assert!(names.contains(&name), "{name}");
    }
    for (lang, _) in CATALOGUES {
        let mut seen = std::collections::BTreeSet::new();
        for c in &moves {
            let help = cli::help(lang, Some(c));
            let words = cli::say(lang, &format!("command.{}.words", c.name), &[]);
            assert!(help.contains(&cli::say(lang, &format!("command.{}.summary", c.name), &[])), "{lang} {}", c.name);
            assert!(help.contains(&format!("{}:\n  {words}\n", cli::say(lang, "help.words", &[]))), "{lang}: {help}");
            assert!(seen.insert(words), "{lang}: {} says what another move's words say", c.name);
        }
        // What `run`'s words do when it finishes an accepted task's integration (F1F-21, F1F-27).
        let run = cli::say(lang, "command.run.words", &[]);
        assert!(run.contains("D-087") && !run.contains("o terminas") && !run.contains("or finish"), "{lang}: {run}");
        let only =
            if lang == "en" { "keeps only Fabrewk's events of it" } else { "guarda solo los eventos de Fabrewk" };
        assert!(run.contains(only), "{lang}: {run}");
        // A command that takes no words says nothing of them.
        let status = COMMANDS.iter().find(|c| c.name == "status").unwrap();
        assert!(!cli::help(lang, Some(status)).contains(&format!("{}:", cli::say(lang, "help.words", &[]))));
    }
}

#[test]
fn formula_1f_4_onboard_inside_an_agent_prints_the_guide_naming_only_commands_that_exist() {
    let fx = product("commands-guide");
    let before = fx.snapshot();
    let ran = fx.run_env(&["onboard"], &[("CLAUDECODE", "1")]);
    ok(&ran);
    assert_eq!(fx.snapshot(), before, "the guide writes nothing");
    assert!(ran.stdout.starts_with(&cli::say("en", "guide.title", &[("version", env!("CARGO_PKG_VERSION"))])));
    assert!(ran.stdout.contains(&cli::say("en", "warning.text", &[])), "{}", ran.stdout);
    // Every person's move is left to the maestro: the guide gives no command that makes one, and says the plan is
    // theirs to apply in their own terminal.
    let person: Vec<&str> = COMMANDS.iter().filter(|c| c.flags.contains(&"say")).map(|c| c.name).collect();
    for (lang, text) in CATALOGUES {
        let runs: Vec<String> = cli::messages(text)
            .into_iter()
            .filter(|(k, _)| k.starts_with("guide.") && k.ends_with(".run"))
            .map(|(_, v)| v)
            .collect();
        assert_eq!(runs.len(), 3, "{lang}");
        for run in &runs {
            let words: Vec<&str> = run.split(' ').collect();
            let parsed = cli::parse(words[1..].iter().map(std::ffi::OsString::from));
            assert!(matches!(parsed, Ok(Parsed::Run { .. } | Parsed::Help(_))), "{lang}: {run}");
            assert!(!person.contains(&words[1]), "{lang}: the guide runs a person's move: {run}");
        }
    }
    // The same in an agent of another tool, and in an installed project.
    let ran = fx.run_env(&["onboard"], &[("CODEX_THREAD_ID", "1")]);
    assert!(ran.status == 0 && ran.stdout.contains(&cli::say("en", "guide.never.text", &[])), "{ran:?}");
    let fx = Fx::new("commands-guide-installed", "published");
    let ran = fx.run_env(&["onboard"], &[("CLAUDECODE", "1")]);
    // It reads no record, as the installation's commands do: in the canonical catalogue.
    assert!(ran.status == 0 && ran.stdout.contains(&cli::say("en", "guide.ask.text", &[])), "{ran:?}");
}

#[test]
fn formula_1f_5_a_proposal_from_the_chat_is_recorded_and_approved_with_no_fermento() {
    let fx = Fx::new("commands-chat", "published");
    // No fermento is read or written for it: there is none.
    fs::remove_file(fx.domain.join("xel/fermento.md")).unwrap();
    fx.commit("no fermento");
    let words = "Agrega ya la regla uno, para resolverlo en el chat.";
    let file = chat(&fx, "chat.json", "xel", words, rules_edit(&fx, 1, "One."));
    let ran = fx.run(&["propose", &file, "--json"]);
    ok(&ran);
    let doc = ran.doc();
    assert_eq!(
        (doc["schema"].as_str(), doc["alias"].as_str(), doc["target"].as_str()),
        (Some("fabrewk.asked/1"), Some("xel"), Some("rules"))
    );
    let id = doc["id"].as_str().unwrap().to_owned();
    assert!(!fx.domain.join("xel/fermento.md").exists());
    let recorded = fx.events("fermento-xel").pop().unwrap();
    assert_eq!(recorded["kind"], "proposal-recorded");
    assert_eq!(recorded["payload"]["asked"], json!({"text": words, "lang": "es-MX"}));
    assert_eq!(recorded["actor"]["kind"], "agent");
    assert!(recorded["payload"].get("idea").is_none() && recorded["say"].is_null());
    ok(&fx.run(&["check"]));
    // The same proposal twice, a maintainer the policy does not list, and a file of the wrong shape write nothing.
    let before = fx.snapshot();
    refused(&fx, &["propose", &file], "RECORD_ID_COLLISION", 1, "es");
    let stranger = chat(&fx, "stranger.json", "nobody", words, rules_edit(&fx, 1, "One."));
    refused(&fx, &["propose", &stranger], "MAINTAINER_UNLISTED", 1, "es");
    let mut bad: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    bad["asked"]["text"] = json!("  ");
    let path = chat(&fx, "bad.json", "xel", "  ", bad["edit"].clone());
    refused(&fx, &["propose", &path], "ANSWER_INVALID", 1, "es");
    bad["edit"]["units"] = json!([]);
    let path = chat(&fx, "bad.json", "xel", words, bad["edit"].clone());
    refused(&fx, &["propose", &path], "ANSWER_INVALID", 1, "es");
    assert_eq!(fx.snapshot(), before);
    // The maestro approves it with the same signed move, and still no fermento is written.
    ok(&fx.run(&["approve", &id, "--say", SAY]));
    assert!(!fx.domain.join("xel/fermento.md").exists());
    let rules = fs::read_to_string(fx.domain.join("RULES.md")).unwrap();
    assert!(rules.contains("One."), "{rules}");
    ok(&fx.run(&["check"]));
    // A second one, discarded in the chat; a later sweep shows a pending one under the words that asked for it.
    let other = chat(&fx, "other.json", "xel", "Y la regla dos.", rules_edit(&fx, 2, "Two."));
    let id = fx.run(&["propose", &other, "--json"]).doc()["id"].as_str().unwrap().to_owned();
    fs::write(fx.domain.join("xel/fermento.md"), fermento(INPUT)).unwrap();
    ok(&fx.run(&["sweep", "xel", "--answer", &answer(&fx, &[])]));
    let zone = fermento_text(&fx);
    // Its title shows the words as code, so that their Markdown hides none of them (F1F-7).
    assert!(zone.contains("` Y la regla dos. `") && zone.contains(&format!("fabrewk approve {id}")), "{zone}");
    ok(&fx.run(&["discard", &id, "--say", "Ya no hace falta."]));
    // Words that hold the old separator's marker as a line are kept as said (F1F-6), and shown on one line.
    let marker = format!("Cita el formato viejo:\n{}\nY la regla tres.", fabrewk_core::fermento::MARKER);
    let quoted = chat(&fx, "marker.json", "xel", &marker, rules_edit(&fx, 3, "Three."));
    ok(&fx.run(&["propose", &quoted]));
    assert_eq!(fx.events("fermento-xel").pop().unwrap()["payload"]["asked"]["text"], json!(marker));
    ok(&fx.run(&["sweep", "xel", "--answer", &answer(&fx, &[])]));
    ok(&fx.run(&["check"]));
    // A contributor's idea goes through their fermento: the chat's proposals are a maestro's (F1F-5).
    let helper =
        format!("\n[maintainers.helper]\nrole = \"contributor\"\nkey = \"{}\"\n", public(&fx.keys, "stranger"));
    let fx = Fx::new_with("commands-chat-contributor", "published", &helper);
    let file = chat(&fx, "helper.json", "helper", "Agrega una regla.", rules_edit(&fx, 1, "One."));
    refused(&fx, &["propose", &file], "ROLE_FORBIDDEN", 1, "es");
    // Its next step names the contributor's own route, their fermento (F1F-26, F1F-31).
    for lang in ["en", "es"] {
        assert!(cli::say(lang, "code.ROLE_FORBIDDEN.next", &[]).contains("fermento"), "{lang}");
    }
}

#[test]
fn formula_1f_6_the_answer_names_each_idea_whose_proposals_are_all_decided_as_one_to_delete() {
    let fx = Fx::new("commands-delete", "published");
    let delete = cli::say("es", "fermento.delete", &[]);
    // Two ideas, each with a proposal: while they wait, no idea is one to delete.
    let ran = fx.run(&["sweep", "xel", "--answer", &answer(&fx, &[(1, rules_edit(&fx, 1, "One."))]), "--json"]);
    ok(&ran);
    let first = ran.doc()["proposals"][0].as_str().unwrap().to_owned();
    assert!(!fermento_text(&fx).contains(&delete));
    // The first is approved; at the next sweep, its idea is named as one to delete, the other not.
    ok(&fx.run(&["approve", &first, "--say", SAY]));
    ok(&fx.run(&["sweep", "xel", "--answer", &answer(&fx, &[(2, rules_edit(&fx, 2, "Two."))])]));
    let zone = fermento_text(&fx);
    assert!(under(&zone, "About 1").contains(&delete), "{zone}");
    assert!(!under(&zone, "About 2").contains(&delete), "{zone}");
    // At every sweep while it stands; the second, discarded, is named too.
    let second = fx.events("fermento-xel").iter().rev().find(|e| e["kind"] == "proposal-recorded").unwrap()["payload"]
        ["id"]
        .as_str()
        .unwrap()
        .to_owned();
    ok(&fx.run(&["discard", &second, "--say", "No hace falta."]));
    ok(&fx.run(&["sweep", "xel", "--answer", &answer(&fx, &[])]));
    let zone = fermento_text(&fx);
    assert!(under(&zone, "About 1").contains(&delete) && under(&zone, "About 2").contains(&delete), "{zone}");
    // A new draft of a decided idea waits again: it is no longer one to delete. A withdrawn draft decides nothing.
    ok(&fx.run(&["sweep", "xel", "--answer", &answer(&fx, &[(1, rules_edit(&fx, 3, "Three."))])]));
    let zone = fermento_text(&fx);
    assert!(!under(&zone, "About 1").contains(&delete) && under(&zone, "About 2").contains(&delete), "{zone}");
    let fx = Fx::new("commands-delete-withdrawn", "published");
    let p = fx.run(&["sweep", "xel", "--answer", &answer(&fx, &[(1, rules_edit(&fx, 1, "One."))]), "--json"]).doc()["proposals"][0]
        .as_str()
        .unwrap()
        .to_owned();
    let mut doc: Value = serde_json::from_slice(&fs::read(fx.root.join(answer(&fx, &[]))).unwrap()).unwrap();
    doc["withdraw"] = json!([p]);
    fs::write(fx.root.join("withdraw.json"), serde_json::to_vec(&doc).unwrap()).unwrap();
    ok(&fx.run(&["sweep", "xel", "--answer", "withdraw.json"]));
    assert!(!fermento_text(&fx).contains(&delete), "{}", fermento_text(&fx));
    // Once the maintainer deletes the idea, the answer names it no more.
    let fx = Fx::new("commands-delete-gone", "published");
    let p = fx.run(&["sweep", "xel", "--answer", &answer(&fx, &[(1, rules_edit(&fx, 1, "One."))]), "--json"]).doc()["proposals"][0]
        .as_str()
        .unwrap()
        .to_owned();
    ok(&fx.run(&["approve", &p, "--say", SAY]));
    fs::write(fx.domain.join("xel/fermento.md"), fermento("# Fermento\n\n2. Second point,\n   on two lines.\n\n"))
        .unwrap();
    ok(&fx.run(&["sweep", "xel", "--answer", &answer(&fx, &[])]));
    assert!(!fermento_text(&fx).contains(&delete), "{}", fermento_text(&fx));
}

/// F1F-14: two ideas of one answer whose drafts give the same identifier (the first 8 digits of a digest, so two may
/// meet) are refused with nothing written, as an identifier the record already holds is.
#[test]
fn f1f_14_two_proposals_of_one_sweep_that_share_an_identifier_are_refused() {
    let fx = Fx::new("commands-collision", "published");
    let (a, b) = ("Edit note 036601.", "Edit note 047760.");
    let edit = rules_edit(&fx, 1, "One.");
    let id = |idea: &str| {
        let mut p = json!({"idea": fabrewk_core::record::sha256_hex(idea.as_bytes())});
        for f in ["target", "base", "units", "keys", "result"] {
            p[f] = edit[f].clone();
        }
        fabrewk_core::record::subject_digest(&json!({"fermento": "xel", "proposal": p})).unwrap()[..8].to_owned()
    };
    assert_eq!(id(a), id(b), "the two passages give one identifier");
    fs::write(fx.domain.join("xel/fermento.md"), fermento(&format!("{a}\n\n{b}\n\n"))).unwrap();
    let rec = json!({"point": "A note", "clarify": "Say it.", "destination": "rules"});
    let rows: Vec<Value> = [a, b].iter().map(|i| json!({"idea": i, "recommendation": rec, "edit": edit})).collect();
    let doc = json!({"agent": serde_json::from_str::<Value>(AGENT).unwrap(), "ideas": rows});
    let path = fx.root.parent().unwrap().join("twins.json");
    fs::write(&path, serde_json::to_vec(&doc).unwrap()).unwrap();
    refused(&fx, &["sweep", "xel", "--answer", path.to_str().unwrap()], "RECORD_ID_COLLISION", 1, "es");
    ok(&fx.run(&["check"]));
}

/// F1F-15: the guide asks for no tool in an import, whose project file declares its tools (D-113 point 2).
#[test]
fn f1f_15_the_guide_leaves_the_tools_out_of_an_import() {
    for (lang, word) in [("en", "import"), ("es", "importación")] {
        for step in ["ask", "assess"] {
            let text = cli::say(lang, &format!("guide.{step}.text"), &[]);
            assert!(text.contains(word) && text.contains("bootstrap/") == (step == "ask"), "{lang} {step}: {text}");
        }
        // What it says to do, not only that it names an import (F1F-22).
        let never = if lang == "en" {
            "--tool once for each tool and never in an import"
        } else {
            "--tool una vez por herramienta y nunca en una importación"
        };
        assert!(cli::say(lang, "guide.assess.text", &[]).contains(never), "{lang}");
    }
}

/// F1F-17 to F1F-19: Git's commands to sign take effect wherever the setting Git reads stands, a worktree's included;
/// a private key Git names beside the public one counts only if it is there; and a plan with no command to run does
/// not say to run them.
#[test]
fn f1f_17_to_19_git_s_commands_to_sign_are_the_ones_that_take_effect() {
    let fx = product("commands-sign-worktree");
    let ana = fx.keys.join("ana.pub").to_str().unwrap().to_owned();
    let args = ["assess", "--alias", "ana", "--key", &ana, "--publication", "published", "--json"];
    // A worktree's own signing key wins over the repository's: the command printed sets the worktree's.
    fx.git(&["config", "extensions.worktreeConfig", "true"]);
    fx.git(&["config", "--worktree", "user.signingkey", fx.keys.join("stranger.pub").to_str().unwrap()]);
    let doc = fx.run(&args).doc();
    assert!(doc["apply"].as_array().unwrap().is_empty(), "{doc}");
    for c in doc["plan"]["next"].as_array().unwrap().iter().filter_map(|c| c["command"].as_str()) {
        fx.program("sh", &["-c", c]);
    }
    let doc = fx.run(&args).doc();
    assert_eq!(doc["plan"]["git"]["signs"], true, "{doc}");
    assert!(!doc["apply"].as_array().unwrap().is_empty(), "{doc}");
    // Git names a private key whose file is not there, beside the public key given: Git cannot sign with it.
    let fx = product("commands-sign-sibling");
    let dir = fx.root.parent().unwrap().join("elsewhere");
    fs::create_dir_all(&dir).unwrap();
    fs::copy(fx.keys.join("ana.pub"), dir.join("ana.pub")).unwrap();
    fx.git(&["config", "user.signingkey", dir.join("ana").to_str().unwrap()]);
    let given = dir.join("ana.pub").to_str().unwrap().to_owned();
    let doc = fx.run(&["assess", "--alias", "ana", "--key", &given, "--publication", "published", "--json"]).doc();
    assert_eq!((doc["plan"]["git"]["signs"].clone(), doc["apply"].clone()), (json!(false), json!([])), "{doc}");
    // A directory where Git names the private key is no key either (F1F-18).
    fs::create_dir(dir.join("ana")).unwrap();
    let doc = fx.run(&["assess", "--alias", "ana", "--key", &given, "--publication", "published", "--json"]).doc();
    assert_eq!((doc["plan"]["git"]["signs"].clone(), doc["apply"].clone()), (json!(false), json!([])), "{doc}");
    // The plan says to run Git's commands and assess again only when it prints one to run and the plan is complete
    // otherwise (F1F-19).
    let tabbed = fx.keys.join("a\tb.pub");
    fs::copy(fx.keys.join("ana.pub"), &tabbed).unwrap();
    let human =
        fx.run(&["assess", "--alias", "ana", "--key", tabbed.to_str().unwrap(), "--publication", "published"]).stdout;
    assert!(!human.contains(&cli::say("en", "assess.cannot-sign", &[])), "{human}");
    let human = fx.run(&["assess", "--key", &given]).stdout;
    assert!(!human.contains(&cli::say("en", "assess.cannot-sign", &[])), "{human}");
    // Two values of the worktree's signing key, the last of which Git reads: the command replaces both (F1F-23).
    let fx2 = product("commands-sign-two");
    let ana = fx2.keys.join("ana.pub").to_str().unwrap().to_owned();
    fx2.git(&["config", "extensions.worktreeConfig", "true"]);
    for v in ["one.pub", "two.pub"] {
        fx2.git(&["config", "--worktree", "--add", "user.signingkey", v]);
    }
    let args = ["assess", "--alias", "ana", "--key", &ana, "--publication", "published", "--json"];
    for c in fx2.run(&args).doc()["plan"]["next"].as_array().unwrap().iter().filter_map(|c| c["command"].as_str()) {
        fx2.program("sh", &["-c", c]);
    }
    assert!(!fx2.run(&args).doc()["apply"].as_array().unwrap().is_empty());
    // A public key whose name does not end in `.pub` is one Git's signer reads as private: no apply (F1F-29).
    let fx3 = product("commands-sign-suffix");
    let plain = fx3.root.parent().unwrap().join("ana-key");
    fs::copy(fx3.keys.join("ana.pub"), &plain).unwrap();
    fx3.git(&["config", "user.signingkey", plain.to_str().unwrap()]);
    let args = ["assess", "--alias", "ana", "--key", plain.to_str().unwrap(), "--publication", "published", "--json"];
    assert_eq!(fx3.run(&args).doc()["apply"], json!([]));
    // A key that is not there gives no command, and the plan does not say to run any.
    let human = fx.run(&["assess", "--alias", "ana", "--key", "nowhere.pub", "--publication", "published"]).stdout;
    assert!(!human.contains(&cli::say("en", "assess.cannot-sign", &[])), "{human}");
}

/// F1F-24, F1F-25: the Git commands apply prints to commit the entry files it left commit them, ignored or not, and
/// nothing else the person staged.
#[test]
fn f1f_24_25_apply_s_git_commands_commit_the_entry_files_alone() {
    let (fx, options) = Fx::installable("commands-entry-files", "own-repository", None);
    fs::write(fx.root.join(".gitignore"), "/AGENTS.md\n").unwrap();
    fx.commit("ignore AGENTS.md");
    fs::write(fx.root.join("README.md"), "staged, not the entry files'\n").unwrap();
    fx.git(&["add", "README.md"]);
    let ran = fx.apply(&options, &[]);
    ok(&ran);
    let run = ran.doc()["run"].as_array().unwrap().iter().map(|c| c.as_str().unwrap().to_owned()).collect::<Vec<_>>();
    fx.program("sh", &["-c", &format!("{} && GIT_EDITOR=\"printf 'entry files\\n' >\" {}", run[0], run[1])]);
    let committed = fx.git(&["show", "--name-only", "--format=", "HEAD"]);
    let mut committed: Vec<&str> = committed.lines().collect();
    committed.sort_unstable();
    assert_eq!(committed, ["AGENTS.md", "CLAUDE.md"]);
    assert_eq!(fx.git(&["diff", "--cached", "--name-only"]), "README.md");
}
