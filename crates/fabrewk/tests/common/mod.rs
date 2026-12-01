//! Fixtures for the command line's tests (core-specification 11.2 rules 2 and 4): a Git repository, SSH keys, a home
//! and a private folder of the fixture's own, all under Cargo's `CARGO_TARGET_TMPDIR`. Git runs only through
//! [`Fx::git`] and the binary only through [`Fx::run`], both with the fixture's home and Git configuration; the
//! record is written with the library without Git (until phase 10's `apply`, as rule 2 says), then committed.
#![allow(dead_code)]

pub mod flow;
pub mod import;

use fabrewk_core::record::{Draft, KeySigner, Say, Session, nonce, sha256_hex, subject_stream};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

pub fn tmp(name: &str) -> PathBuf {
    sweep_ended("cli-");
    static N: AtomicUsize = AtomicUsize::new(0);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "cli-{name}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The environment every program of a fixture runs with: nothing of the machine's but `PATH`.
pub fn isolate(c: &mut Command, home: &Path, path: Option<&std::ffi::OsStr>) {
    c.env_clear()
        .env("PATH", path.map(|p| p.to_owned()).or_else(|| std::env::var_os("PATH")).unwrap_or_default())
        .env("HOME", home)
        .env("XDG_CONFIG_HOME", home.join(".config"))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", home.join(".gitconfig"))
        // No maintenance in the background, which would write while a test compares the tree.
        .env("GIT_CONFIG_COUNT", "2")
        .env("GIT_CONFIG_KEY_0", "maintenance.auto")
        .env("GIT_CONFIG_VALUE_0", "false")
        .env("GIT_CONFIG_KEY_1", "gc.auto")
        .env("GIT_CONFIG_VALUE_1", "0")
        .env("LC_ALL", "C");
}

/// What the binary did.
#[derive(Debug)]
pub struct Ran {
    pub status: i32,
    pub stdout: String,
    pub stderr: String,
}

impl Ran {
    /// The `--json` document on standard output.
    pub fn doc(&self) -> Value {
        serde_json::from_str(&self.stdout).unwrap_or_else(|e| panic!("{e}: {self:?}"))
    }

    pub fn all(&self) -> String {
        format!("{}{}", self.stdout, self.stderr)
    }
}

/// A fixture: a repository holding the domain, the maestro `xel`'s key and a stranger's, and a home.
pub struct Fx {
    pub root: PathBuf,
    pub domain: PathBuf,
    pub home: PathBuf,
    pub keys: PathBuf,
    /// The `PATH` the binary runs with, when not the machine's: a fake builder's, before the machine's.
    pub path: Option<std::ffi::OsString>,
}

pub fn public(keys: &Path, who: &str) -> String {
    std::fs::read_to_string(keys.join(format!("{who}.pub"))).unwrap().trim().to_owned()
}

/// The project file the fixtures adopt: `xel` as maestro, English as the canonical language.
pub fn policy_text(keys: &Path) -> String {
    format!(
        "[project]\nname = \"fixture\"\n\n[maintainers.xel]\nrole = \"maestro\"\nkey = \"{}\"\n\n[languages]\ncanonicalDocumentationLanguage = \"en\"\n",
        public(keys, "xel")
    )
}

/// The input of the fixtures' fermento: two points.
pub const INPUT: &str = "# Fermento\n\n## Proposals\n\n1. First point.\n\n2. Second point,\n   on two lines.\n\n";

/// A fermento made of `input` under the Maestro heading and over the Agent heading, as `xel`'s `es-MX` writes them
/// (formula 1e point 1).
pub fn fermento(input: &str) -> String {
    format!("## Maestro [input]\n{input}## Agente [output]\n")
}

/// A fermento of the form formula 1c wrote: `input` under the line `MAESTRO:` and over the line `AGENTE:`.
pub fn lines_fermento(input: &str) -> String {
    format!("MAESTRO:\n{input}AGENTE:\n")
}

/// A fermento of the form before formula 1c: `input` and the separator block of the catalogue's `en` (REQ-FER-1).
pub fn old_fermento(input: &str) -> String {
    format!("{input}{}", fabrewk_core::fermento::block("en", "xel"))
}

/// `xel`'s personal file: agents and messages in `es-MX`.
pub const PERSONAL: &str = "[maintainer]\nalias = \"xel\"\n\n[languages]\nagentInteraction = \"es-MX\"\n";

impl Fx {
    /// A repository with the domain, its ignore file, the project file and `xel`'s personal file, and Git's signing key
    /// set to `xel`'s, committed; in a `mode` other than `published` the product ignores the domain instead of
    /// committing it. No record yet.
    pub fn bare(name: &str, mode: &str) -> Fx {
        Fx::bare_with(name, mode, "")
    }

    /// [`Fx::bare`] with `more` appended to the project file.
    pub fn bare_with(name: &str, mode: &str, more: &str) -> Fx {
        let base = tmp(name);
        let (root, home, keys) = (base.join("repo"), base.join("home"), base.join("keys"));
        let domain = root.join(".brewstillery");
        for d in [&domain.join("xel"), &home, &keys] {
            std::fs::create_dir_all(d).unwrap();
        }
        let fx = Fx { root, domain, home, keys, path: None };
        for alias in ["xel", "stranger"] {
            let key = fx.keys.join(alias);
            fx.program("ssh-keygen", &["-q", "-t", "ed25519", "-N", "", "-C", alias, "-f", key.to_str().unwrap()]);
        }
        std::fs::write(fx.domain.join(".gitignore"), fabrewk_core::domain::GITIGNORE).unwrap();
        std::fs::write(fx.domain.join("settings.toml"), policy_text(&fx.keys) + more).unwrap();
        std::fs::write(fx.domain.join("xel/settings.toml"), PERSONAL).unwrap();
        std::fs::write(fx.domain.join("xel/fermento.md"), fermento(INPUT)).unwrap();
        std::fs::write(fx.root.join("README.md"), "fixture\n").unwrap();
        fx.git(&["init", "-q", "-b", "main"]);
        for (k, v) in [("user.name", "Fixture"), ("user.email", "fixture@example.invalid"), ("commit.gpgsign", "false")]
        {
            fx.git(&["config", k, v]);
        }
        fx.git(&["config", "user.signingkey", fx.keys.join("xel.pub").to_str().unwrap()]);
        if mode != "published" {
            std::fs::write(fx.root.join(".git/info/exclude"), "/.brewstillery/\n").unwrap();
        }
        fx.commit("fixture");
        fx
    }

    /// [`Fx::bare`] with the policy adopted and the publication mode decided as `mode`, all committed.
    pub fn new(name: &str, mode: &str) -> Fx {
        Fx::new_with(name, mode, "")
    }

    /// [`Fx::new`] with `more` appended to the project file.
    pub fn new_with(name: &str, mode: &str, more: &str) -> Fx {
        let fx = Fx::bare_with(name, mode, more);
        fx.adopt(mode);
        if mode == "published" {
            fx.commit("record");
        }
        fx
    }

    /// Runs `program` with the fixture's environment in its root; panics if it fails.
    pub fn program(&self, program: &str, args: &[&str]) -> String {
        let mut c = Command::new(program);
        isolate(&mut c, &self.home, None);
        let out = c.current_dir(if self.root.exists() { &self.root } else { &self.keys }).args(args).output().unwrap();
        assert!(out.status.success(), "{program} {args:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8(out.stdout).unwrap()
    }

    pub fn git(&self, args: &[&str]) -> String {
        self.program("git", args).trim_end().to_owned()
    }

    pub fn commit(&self, message: &str) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "--allow-empty", "-m", message]);
    }

    /// Writes the views a write command would have left for the record as it stands (REQ-VIEW-3): the helpers that
    /// write events through the library call it, so that `check` finds the views fresh.
    pub fn regen(&self) {
        let record = fabrewk_core::record::replay(&self.domain, &fabrewk_core::identity::PolicyVerifier).unwrap();
        fabrewk_core::view::write(&self.domain, &record).unwrap();
    }

    pub fn signer(&self) -> KeySigner {
        KeySigner(self.keys.join("xel"))
    }

    fn draft(&self, kind: &str, policy: &str, payload: Value) -> Draft {
        let actor = json!({"kind": "person", "alias": "xel", "role": "maestro"});
        let say = Some(Say { text: "Lo decido.".into(), lang: "es-MX".into() });
        Draft { kind: kind.into(), actor, policy: policy.into(), instance: "SHA256:fixture".into(), say, payload }
    }

    /// Writes the project events `apply` would: the policy adopted (citing itself), then the mode decided.
    pub fn adopt(&self, mode: &str) {
        let text = std::fs::read_to_string(self.domain.join("settings.toml")).unwrap();
        let digest = sha256_hex(text.as_bytes());
        let mut s = Session::begin(&self.domain, None, &fabrewk_core::identity::PolicyVerifier).unwrap();
        let payload = json!({"content": text, "digest": digest, "heads": {}, "widened": []});
        let head =
            s.append("project", None, &self.draft("policy-adopted", &digest, payload), Some(&self.signer())).unwrap();
        let payload = json!({"mode": mode, "warningShown": mode == "unpublished"});
        let d = self.draft("publication-decided", &digest, payload);
        s.append("project", Some(&head), &d, Some(&self.signer())).unwrap();
        s.finish(&fabrewk_core::identity::PolicyVerifier, &[]).unwrap();
        self.regen();
    }

    /// Writes the baseline `apply` would: the digest of the alambique as it stands, approved by `xel`.
    pub fn baseline(&self) {
        let policy = sha256_hex(std::fs::read_to_string(self.domain.join("settings.toml")).unwrap().as_bytes());
        let digest = sha256_hex(&std::fs::read(self.domain.join("ALAMBIQUE.md")).unwrap());
        let mut s = Session::begin(&self.domain, None, &fabrewk_core::identity::PolicyVerifier).unwrap();
        let head = s.head("alambique").unwrap();
        let d = self.draft("alambique-baseline", &policy, json!({"digest": digest}));
        s.append("alambique", head.as_ref(), &d, Some(&self.signer())).unwrap();
        s.finish(&fabrewk_core::identity::PolicyVerifier, &[]).unwrap();
        self.regen();
    }

    /// Writes `text` as the alambique and its baseline; in `published` mode commits both.
    pub fn alambique(&self, text: &str, mode: &str) {
        std::fs::write(self.domain.join("ALAMBIQUE.md"), text).unwrap();
        self.baseline();
        if mode == "published" {
            self.commit("alambique");
        }
    }

    /// Proposes, as an agent, a stage with one task; gives their identifiers.
    pub fn stage_and_task(&self) -> (String, String) {
        self.stage_and_task_by(json!({"kind": "agent", "tool": "codex", "provider": "openai", "modelRequested": "gpt-6.1-sol", "modelObserved": null}))
    }

    /// A stage and its task, proposed by `agent` (an actor's object) through the library.
    pub fn stage_and_task_by(&self, agent: Value) -> (String, String) {
        let digest = sha256_hex(std::fs::read_to_string(self.domain.join("settings.toml")).unwrap().as_bytes());
        let draft = |kind: &str, mut payload: Value| {
            payload["nonce"] = json!(nonce().unwrap());
            let stream = subject_stream(kind, &payload).unwrap();
            let d = Draft {
                kind: kind.into(),
                actor: agent.clone(),
                policy: digest.clone(),
                instance: "SHA256:fixture".into(),
                say: None,
                payload,
            };
            (stream, d)
        };
        let mut s = Session::begin(&self.domain, None, &fabrewk_core::identity::PolicyVerifier).unwrap();
        let stage = json!({"lang": "en", "goal": "Build it.", "budget": {"dispatches": 6, "minutes": 120}, "checks": {}, "settings": {}});
        let (stage, d) = draft("stage-proposed", stage);
        s.append(&stage, None, &d, None).unwrap();
        let task = json!({
            "stage": &stage["stage-".len()..], "lang": "en", "goal": "Make it.",
            "requirements": [{"text": "It builds.", "criterion": "cargo build passes"}],
            "base": self.git(&["rev-parse", "HEAD"]), "dependencies": [], "allowed": ["src/**"],
            "profiles": {"build": "build", "review": "review"}, "checks": [],
            "limits": {"rounds": 3, "dispatches": 6, "minutes": 120}, "delegationLanguage": "en", "settings": {},
        });
        let (task, d) = draft("task-proposed", task);
        s.append(&task, None, &d, None).unwrap();
        s.finish(&fabrewk_core::identity::PolicyVerifier, &[]).unwrap();
        self.regen();
        (stage["stage-".len()..].to_owned(), task["task-".len()..].to_owned())
    }

    /// The private folder of the fixture's home.
    pub fn folder(&self) -> PathBuf {
        self.home.join(".config/fabrewk")
    }

    /// Runs the built binary in the fixture's root.
    pub fn run(&self, args: &[&str]) -> Ran {
        self.run_with(args, None)
    }

    /// As [`Fx::run`], with `PATH` replaced.
    pub fn run_with(&self, args: &[&str], path: Option<&std::ffi::OsStr>) -> Ran {
        run_in(&self.root, &self.home, args, path.or(self.path.as_deref()))
    }

    /// As [`Fx::run`], with arguments that need not be UTF-8 and variables added to the environment.
    pub fn run_os(&self, args: &[std::ffi::OsString], env: &[(&str, &std::ffi::OsStr)]) -> Ran {
        let mut c = Command::new(env!("CARGO_BIN_EXE_fabrewk"));
        isolate(&mut c, &self.home, self.path.as_deref());
        for (k, v) in env {
            c.env(k, v);
        }
        let out = c.current_dir(&self.root).args(args).output().unwrap();
        Ran {
            status: out.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        }
    }

    /// As [`Fx::run`], with variables added to the environment.
    pub fn run_env(&self, args: &[&str], env: &[(&str, &str)]) -> Ran {
        let args: Vec<std::ffi::OsString> = args.iter().map(Into::into).collect();
        let env: Vec<(&str, &std::ffi::OsStr)> = env.iter().map(|(k, v)| (*k, std::ffi::OsStr::new(*v))).collect();
        self.run_os(&args, &env)
    }

    /// Every event of `stream`, in order, as JSON.
    pub fn events(&self, stream: &str) -> Vec<Value> {
        let dir = self.domain.join("data/events").join(stream);
        let mut files: Vec<PathBuf> =
            std::fs::read_dir(&dir).map(|d| d.map(|e| e.unwrap().path()).collect()).unwrap_or_default();
        files.retain(|f| f.extension().is_some_and(|e| e == "json"));
        files.sort();
        files.iter().map(|f| serde_json::from_slice(&std::fs::read(f).unwrap()).unwrap()).collect()
    }

    /// As [`Fx::edit_policy`], committing with a fixed author, whatever the repository's own configuration says.
    pub fn edit_policy_as(&self, text: &str) {
        std::fs::write(self.domain.join("settings.toml"), text).unwrap();
        self.git(&["add", ".brewstillery/settings.toml"]);
        self.git(&["-c", "user.name=Fixture", "commit", "-q", "-m", "policy"]);
    }

    /// Replaces the project file with `text` and commits it.
    pub fn edit_policy(&self, text: &str) {
        std::fs::write(self.domain.join("settings.toml"), text).unwrap();
        self.git(&["add", ".brewstillery/settings.toml"]);
        self.git(&["commit", "-q", "-m", "policy"]);
    }

    /// [`Fx::new_with`] with the catalogue of [`BUILDER`], a fake Claude Code that runs `script` in its cell when it
    /// is dispatched (its preflight passes), its directory first in `PATH`, and a credential in the home that expires
    /// in 2100 (part 9e).
    pub fn builder(name: &str, mode: &str, script: &str) -> Fx {
        Fx::builder_with(name, mode, script, "")
    }

    /// [`Fx::builder`] with `more` appended to the project file.
    pub fn builder_with(name: &str, mode: &str, script: &str, more: &str) -> Fx {
        Fx::new_with(name, mode, &format!("{BUILDER}{more}")).tooled(script)
    }

    /// The fake builder of [`Fx::builder`], with its directory first in `PATH` and its credential in the home.
    pub fn tooled(mut self, script: &str) -> Fx {
        let fx = &mut self;
        let dir = fx.root.parent().unwrap().join("tool/versions");
        std::fs::create_dir_all(&dir).unwrap();
        fx.fake(script);
        let path =
            std::env::join_paths(std::iter::once(dir).chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())));
        fx.path = Some(path.unwrap());
        std::fs::create_dir_all(fx.home.join(".claude")).unwrap();
        let credential = fx.home.join(".claude/.credentials.json");
        std::fs::write(&credential, "{\"claudeAiOauth\":{\"accessToken\":\"fixture\",\"expiresAt\":4102444800000}}")
            .unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&credential, std::fs::Permissions::from_mode(0o600)).unwrap();
        self
    }

    /// A product repository installed by a real `assess` and `apply` (part 10b) in `mode`, as the maestro `xel` (the
    /// fixture's key, which Git signs with), with Claude Code as its tool, in `es-MX`; `alambique`, when given, placed
    /// before (committed with the product in `published`) and kept. Then, as the plan's next steps say, the project
    /// file gains [`BUILDER`]'s models and profiles and `xel`'s fermento [`INPUT`], committed where the mode commits,
    /// and a maestro adopts it.
    pub fn applied(name: &str, mode: &str, alambique: Option<&str>) -> Fx {
        let (fx, options) = Fx::installable(name, mode, alambique);
        let ran = fx.apply(&options, &[]);
        assert_eq!(ran.status, 0, "{ran:?}");
        let models = &BUILDER[BUILDER.find("[models.").unwrap()..];
        let text = std::fs::read_to_string(fx.domain.join("settings.toml")).unwrap();
        std::fs::write(fx.domain.join("settings.toml"), format!("{text}\n{models}")).unwrap();
        let (fermento, parts) = fabrewk_core::fermento::open(&fx.domain, "xel", "es").unwrap();
        let (above, below) = (&fermento[..parts.input_start], &fermento[parts.input_end..]);
        std::fs::write(fx.domain.join("xel/fermento.md"), format!("{above}{INPUT}{below}")).unwrap();
        let at = |dir: &Path| ["-C".to_owned(), dir.to_str().unwrap().to_owned()];
        let git = |dir: &Path, args: &[&str]| {
            let all: Vec<String> = at(dir).into_iter().chain(args.iter().map(|a| a.to_string())).collect();
            fx.git(&all.iter().map(String::as_str).collect::<Vec<_>>());
        };
        let place = match mode {
            "published" => Some((fx.root.clone(), ".brewstillery")),
            "own-repository" => Some((fx.domain.clone(), ".")),
            _ => None,
        };
        if let Some((dir, path)) = place {
            git(&dir, &["add", "--", path]);
            git(&dir, &["commit", "-q", "-m", "models"]);
        }
        let widen = ["--widen", "models.sonnet", "--widen", "profiles.build", "--widen", "profiles.review"];
        let adopted = fx.run(&[&["adopt", "--say", "Lo decido."][..], &widen].concat());
        assert_eq!(adopted.status, 0, "{adopted:?}");
        fx
    }

    /// `apply` of the plan `assess` gives with `options` now, its words `Lo decido.`, with `env`.
    pub fn apply(&self, options: &[String], env: &[(&str, &str)]) -> Ran {
        let opts: Vec<&str> = options.iter().map(String::as_str).collect();
        let assessed = self.run(&[&["assess", "--json"][..], &opts].concat());
        assert_eq!(assessed.status, 0, "{assessed:?}");
        let digest = assessed.doc()["digest"].as_str().unwrap().to_owned();
        self.apply_digest(&digest, options, env)
    }

    /// `apply <digest> <options> --say 'Lo decido.' --json`, with `env`.
    pub fn apply_digest(&self, digest: &str, options: &[String], env: &[(&str, &str)]) -> Ran {
        let opts: Vec<&str> = options.iter().map(String::as_str).collect();
        self.run_env(&[&["apply", digest][..], &opts, &["--say", "Lo decido.", "--json"]].concat(), env)
    }

    /// A product repository ready for `apply` in `mode` (see [`Fx::applied`]), and `assess`'s options for it.
    pub fn installable(name: &str, mode: &str, alambique: Option<&str>) -> (Fx, Vec<String>) {
        let base = tmp(name);
        let (root, home, keys) = (base.join("repo"), base.join("home"), base.join("keys"));
        for d in [&root, &home, &keys] {
            std::fs::create_dir_all(d).unwrap();
        }
        let fx = Fx { domain: root.join(".brewstillery"), root, home, keys, path: None };
        for alias in ["xel", "stranger"] {
            let key = fx.keys.join(alias);
            fx.program("ssh-keygen", &["-q", "-t", "ed25519", "-N", "", "-C", alias, "-f", key.to_str().unwrap()]);
        }
        std::fs::write(fx.root.join("README.md"), "fixture\n").unwrap();
        std::fs::write(fx.home.join(".gitconfig"), "[user]\n\tname = Fixture\n\temail = fixture@example.invalid\n")
            .unwrap();
        fx.git(&["init", "-q", "-b", "main"]);
        fx.git(&["config", "commit.gpgsign", "false"]);
        fx.git(&["config", "user.signingkey", fx.keys.join("xel.pub").to_str().unwrap()]);
        fx.commit("fixture");
        if let Some(text) = alambique {
            std::fs::create_dir_all(&fx.domain).unwrap();
            std::fs::write(fx.domain.join("ALAMBIQUE.md"), text).unwrap();
            if mode == "published" {
                fx.commit("alambique");
            }
        }
        let key = fx.keys.join("xel.pub").to_str().unwrap().to_owned();
        let options = ["--alias", "xel", "--key", &key, "--publication", mode, "--tool", "claude", "--lang", "es-MX"];
        (fx, options.map(String::from).into())
    }

    /// Replaces the fake builder's script (see [`Fx::builder`]): its version; dispatched as a reviewer, the script
    /// [`Fx::reviewer`] wrote, else [`review`] accepting; then `script`. The recorded real review (11.2 rule 3) is beside
    /// it, as `review.jsonl`.
    pub fn fake(&self, script: &str) {
        let dir = self.root.parent().unwrap().join("tool/versions");
        let recorded = concat!(env!("CARGO_MANIFEST_DIR"), "/../adapter-claude/tests/streams/review.jsonl");
        std::fs::copy(recorded, dir.join("review.jsonl")).unwrap();
        let accept = review(r#"{"verdict":"accept","findings":[]}"#);
        let review = format!(
            "case \"$*\" in *'\"role\": \"review\"'*) d=$(dirname \"$0\"); [ -f \"$d/reviewer\" ] && exec sh \"$d/reviewer\" \"$@\"\n{accept}exit 0;; esac"
        );
        self.fake_raw(&format!(
            "case \"$1\" in --version) echo '2.1.316 (Claude Code)'; exit 0;; esac\n{review}\n{script}"
        ));
    }

    /// The fake reviewer's script (see [`Fx::fake`]), run with the dispatch's arguments; `None` gives back the accepting
    /// one.
    pub fn reviewer(&self, script: Option<&str>) {
        let file = self.root.parent().unwrap().join("tool/versions/reviewer");
        match script {
            Some(s) => std::fs::write(&file, s).unwrap(),
            None => _ = std::fs::remove_file(&file),
        }
    }

    /// Replaces the fake builder with a shell script of `script` alone.
    pub fn fake_raw(&self, script: &str) {
        use std::os::unix::fs::PermissionsExt;
        let exe = self.root.parent().unwrap().join("tool/versions/claude");
        let _ = std::fs::remove_file(&exe);
        std::fs::write(&exe, format!("#!/bin/sh\n{script}")).unwrap();
        std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// Starts the built binary with `args` in the fixture's root, as [`Fx::run`] runs it, without waiting for it.
    pub fn spawn(&self, args: &[&str]) -> std::process::Child {
        let mut c = Command::new(env!("CARGO_BIN_EXE_fabrewk"));
        isolate(&mut c, &self.home, self.path.as_deref());
        c.current_dir(&self.root).args(args).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped());
        c.spawn().unwrap()
    }

    /// Every file and directory under the root, the home and the keys, with its mode and bytes.
    pub fn snapshot(&self) -> BTreeMap<PathBuf, (u32, Vec<u8>)> {
        let mut out = BTreeMap::new();
        for dir in [&self.root, &self.home] {
            walk(dir, &mut out);
        }
        out
    }
}

fn walk(dir: &Path, out: &mut BTreeMap<PathBuf, (u32, Vec<u8>)>) {
    use std::os::unix::fs::PermissionsExt;
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let meta = std::fs::symlink_metadata(&path).unwrap();
        // A link's target, as written and never followed, so that a changed target is a change.
        let bytes = if meta.is_file() {
            std::fs::read(&path).unwrap_or_default()
        } else if meta.file_type().is_symlink() {
            std::fs::read_link(&path).map(|t| t.into_os_string().into_encoded_bytes()).unwrap_or_default()
        } else {
            Vec::new()
        };
        out.insert(path.clone(), (meta.permissions().mode(), bytes));
        if meta.is_dir() {
            walk(&path, out);
        }
    }
}

/// Runs the built binary in `dir` with `home` as its home.
pub fn run_in(dir: &Path, home: &Path, args: &[&str], path: Option<&std::ffi::OsStr>) -> Ran {
    let mut c = Command::new(env!("CARGO_BIN_EXE_fabrewk"));
    isolate(&mut c, home, path);
    let out = c.current_dir(dir).args(args).output().unwrap();
    Ran {
        status: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8(out.stdout).unwrap(),
        stderr: String::from_utf8(out.stderr).unwrap(),
    }
}

/// A Python program that runs its arguments on a new pseudo-terminal, its controlling terminal, typing what it reads
/// from its standard input and then the end of input: it prints what the terminal showed, its line ends as written,
/// and exits with the program's status.
pub const DRIVE: &str = r#"
import os, pty, sys
typed = sys.stdin.buffer.read()
pid, fd = pty.fork()
if pid == 0:
    os.execv(sys.argv[1], sys.argv[1:])
os.write(fd, typed + b"\x04")
out = b""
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

/// A directory holding links to the programs named, found in this process's `PATH`, and nothing else.
pub fn path_with(base: &Path, programs: &[&str]) -> std::ffi::OsString {
    let bin = base.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    for p in programs {
        let found = std::env::split_paths(&std::env::var_os("PATH").unwrap()).map(|d| d.join(p)).find(|f| f.is_file());
        std::os::unix::fs::symlink(found.unwrap_or_else(|| panic!("{p} is needed by the test")), bin.join(p)).unwrap();
    }
    bin.into_os_string()
}

/// A test that fails between taking a permission away and giving it back leaves no directory its owner cannot
/// remove: dropping a fixture gives the owner access to every directory under it.
impl Drop for Fx {
    fn drop(&mut self) {
        fn open(dir: &Path) {
            use std::os::unix::fs::PermissionsExt;
            let Ok(meta) = std::fs::symlink_metadata(dir) else { return };
            if meta.is_dir() {
                let _ =
                    std::fs::set_permissions(dir, std::fs::Permissions::from_mode(meta.permissions().mode() | 0o700));
                for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                    open(&entry.path());
                }
            }
        }
        if let Some(base) = self.root.parent() {
            open(base);
        }
    }
}

/// The catalogue a fake builder's fixture adopts: Claude Code, one model, a builder's and a reviewer's profile, each
/// with a minute (part 9e).
pub const BUILDER: &str = "\n[tools.claude]\nadapter = \"claude-code\"\nproviders = [\"anthropic\"]\n\n[providers.anthropic]\nallowed = true\n\n[models.sonnet]\nprovider = \"anthropic\"\nid = \"claude-sonnet-5-5\"\nefforts = [\"low\"]\n\n[profiles.build]\nkind = \"build\"\ntool = \"claude\"\nmodel = \"sonnet\"\neffort = \"low\"\nminutes = 1\n\n[profiles.review]\nkind = \"review\"\ntool = \"claude\"\nmodel = \"sonnet\"\neffort = \"low\"\nminutes = 1\n";

/// The stream of a fake builder's successful run: its model, its summary and its tokens, cached ones included.
pub const SUCCESS: &str = r#"echo '{"type":"system","subtype":"init","model":"claude-sonnet-5-5"}'
echo '{"type":"result","subtype":"success","is_error":false,"structured_output":{"summary":"Done."},"usage":{"input_tokens":10,"cache_creation_input_tokens":2,"output_tokens":5,"cache_read_input_tokens":7}}'
"#;

/// A fake reviewer's stream, as a script: it reads one file of its copy, which the audit counts as an examination, then
/// gives `result` (a review's JSON), with one token read and one written.
pub fn review(result: &str) -> String {
    format!(
        r#"echo '{{"type":"system","subtype":"init","model":"claude-sonnet-5-5"}}'
echo '{{"type":"assistant","message":{{"content":[{{"type":"tool_use","id":"u1","name":"Read","input":{{"file_path":"/work/README.md"}}}}]}}}}'
echo '{{"type":"user","message":{{"content":[{{"type":"tool_result","tool_use_id":"u1","content":"read","is_error":false}}]}}}}'
echo '{{"type":"result","subtype":"success","is_error":false,"structured_output":{result},"usage":{{"input_tokens":1,"cache_creation_input_tokens":0,"output_tokens":1,"cache_read_input_tokens":0}}}}'
"#
    )
}

/// Removes, once per test process, the fixtures of test processes that have ended (their names carry the process's
/// identifier), opening every directory first; so that runs that repeat, as mutation testing does, do not fill the
/// disk (session 21).
fn sweep_ended(prefix: &str) {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        fn open(dir: &Path) {
            use std::os::unix::fs::PermissionsExt;
            let Ok(meta) = std::fs::symlink_metadata(dir) else { return };
            if meta.is_dir() {
                let _ =
                    std::fs::set_permissions(dir, std::fs::Permissions::from_mode(meta.permissions().mode() | 0o700));
                for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                    open(&entry.path());
                }
            }
        }
        for entry in std::fs::read_dir(env!("CARGO_TARGET_TMPDIR")).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let pid =
                name.strip_prefix(prefix).and_then(|rest| rest.rsplit('-').nth(1)).and_then(|p| p.parse::<u32>().ok());
            if pid.is_some_and(|p| p != std::process::id() && !Path::new(&format!("/proc/{p}")).exists()) {
                open(&entry.path());
                let _ = std::fs::remove_dir_all(entry.path());
            }
        }
    });
}

/// A human output holds no placeholder, no internal key and no command the declaration refuses (PD-36, PD-38); a
/// command quoted for a shell is parsed through the shells by the commands' tests (formula 1f point 1).
pub fn whole(text: &str) {
    assert!(!text.contains(['{', '}']), "a placeholder: {text}");
    assert!(!text.contains("(a message the catalogue lacks)") && !text.contains("(un mensaje que falta"), "{text}");
    for line in text.lines().map(str::trim).filter(|l| l.starts_with("fabrewk ") && !l.contains(['<', '[', '\''])) {
        let words: Vec<&str> = line.split(' ').collect();
        assert!(fabrewk_core::cli::parse(words[1..].iter().map(std::ffi::OsString::from)).is_ok(), "{line}");
    }
}

/// Runs `args` as a person and with `--json`; asserts that nothing changed on disk, the exit status, that the code
/// is in both outputs with the catalogue's reason and next step in `lang`, and that a command to run parses (11.2
/// rule 4). Gives the document's entry for the code.
pub fn refused(fx: &Fx, args: &[&str], code: &str, exit: i32, lang: &str) -> Value {
    refused_as(fx, args, &[], code, exit, lang, false)
}

/// [`refused`] with `env` added to the environment, as inside an agent (formula 1b).
pub fn refused_env(fx: &Fx, args: &[&str], env: &[(&str, &str)], code: &str, exit: i32, lang: &str) -> Value {
    refused_as(fx, args, env, code, exit, lang, false)
}

/// [`refused`] for a write command whose Git failed (D-083, D-086 point 3): each of the two runs keeps, and writes
/// only, Git's standard error and exit status in a `local/evidence/git-…/` directory of its own (`0700`, its files
/// `0600`), which the refusal's detail names.
pub fn refused_keeping_git(fx: &Fx, args: &[&str], code: &str, exit: i32, lang: &str) -> Value {
    refused_as(fx, args, &[], code, exit, lang, true)
}

fn refused_as(fx: &Fx, args: &[&str], env: &[(&str, &str)], code: &str, exit: i32, lang: &str, git: bool) -> Value {
    // A write command's refusal is one its declaration lists, so its help and the reference name it (REQ-CLI-1).
    let command = fabrewk_core::cli::COMMANDS.iter().find(|c| Some(&c.name) == args.first());
    if let Some(c) = command.filter(|c| fabrewk_core::cli::writes(c)) {
        let listed: Vec<String> = fabrewk_core::cli::refusals(c).iter().map(|r| r.to_string()).collect();
        assert!(listed.iter().any(|r| r == code), "{} does not declare {code}", c.name);
    }
    let before = fx.snapshot();
    let human = fx.run_env(args, env);
    let json = fx.run_env(&[args, &["--json"]].concat(), env);
    let (mut before, mut after) = (before, fx.snapshot());
    if git {
        let store = fx.domain.join("local/evidence");
        let dirs: Vec<PathBuf> =
            after.keys().filter(|p| p.parent() == Some(&*store) && !before.contains_key(*p)).cloned().collect();
        assert_eq!(dirs.len(), 2, "{args:?}: one kept by each run: {dirs:?}");
        for d in &dirs {
            assert!(d.file_name().unwrap().to_str().unwrap().starts_with("git-"), "{d:?}");
            assert!(human.all().contains(d.to_str().unwrap()) || json.stdout.contains(d.to_str().unwrap()), "{d:?}");
            assert_eq!(after[d].0 & 0o777, 0o700, "{d:?}");
            for f in ["stderr", "status"] {
                assert_eq!(after[&d.join(f)].0 & 0o777, 0o600, "{d:?} {f}");
            }
            assert!(!after[&d.join("stderr")].1.is_empty(), "{d:?}");
        }
        after.retain(|p, _| !dirs.iter().any(|d| p.starts_with(d)));
        before.remove(&store);
        after.remove(&store);
    }
    assert_eq!(after, before, "{args:?} wrote");
    assert_eq!((human.status, json.status), (exit, exit), "{args:?}: {human:?}");
    whole(&human.all());
    assert!(
        human.all().contains(&format!("{code}: {}", fabrewk_core::cli::say(lang, &format!("code.{code}.reason"), &[]))),
        "{human:?}"
    );
    assert!(human.all().contains(&fabrewk_core::cli::say(lang, &format!("code.{code}.next"), &[])), "{human:?}");
    let doc = json.doc();
    let list = if doc["schema"] == "fabrewk.check/4" { &doc["findings"] } else { &doc["refusals"] };
    let entry = list.as_array().unwrap().iter().find(|e| e["code"] == code).unwrap_or_else(|| panic!("{code}: {doc}"));
    assert_eq!(entry["next"], fabrewk_core::cli::say(lang, &format!("code.{code}.next"), &[]));
    // The human output names where and the detail exactly when the document has them.
    for (field, label) in [("path", "ui.where"), ("detail", "ui.detail")] {
        let label = format!("  {}: ", fabrewk_core::cli::say(lang, label, &[]));
        match entry[field].as_str().filter(|v| !v.is_empty()) {
            // Each run keeps Git's output in a directory of its own, which its detail names last.
            Some(v) if git => assert!(human.all().contains(&format!("{label}{}", v.rsplit_once(' ').unwrap().0))),
            Some(v) => assert!(human.all().contains(&format!("{label}{v}\n")), "{field}: {human:?}"),
            None => assert!(!human.all().contains(&label), "{field}: {human:?}"),
        }
    }
    if let Some(run) = entry["run"].as_str() {
        assert!(human.all().contains(run));
        assert!(matches!(
            fabrewk_core::cli::parse(run.split(' ').skip(1).map(std::ffi::OsString::from)),
            Ok(fabrewk_core::cli::Parsed::Run { .. })
        ));
    }
    entry.clone()
}

/// A stage with one task proposed on the fixture's head, `stage` and `task` merged into their defaults (allowed files
/// `src/**`, the builder's and the reviewer's profiles of [`BUILDER`]), authorized and run until verified (part 9g);
/// gives the task's identifier.
pub fn verified_task(fx: &Fx, stage: Value, task: Value) -> String {
    let head = fx.git(&["rev-parse", "HEAD"]);
    let mut s = json!({"lang": "en", "goal": "Build it.", "budget": {"dispatches": 6, "minutes": 120}, "checks": {}, "settings": {}});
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
    let file = fx.root.join("plan.json");
    std::fs::write(&file, serde_json::to_vec(&json!({"stage": s, "tasks": [t]})).unwrap()).unwrap();
    let ran = fx.run(&["propose", "plan.json", "--json"]);
    std::fs::remove_file(&file).unwrap();
    assert_eq!(ran.status, 0, "{ran:?}");
    let id = ran.doc()["tasks"][0]["id"].as_str().unwrap().to_owned();
    let digest = fx.run(&["status", &id, "--json"]).doc()["shown"]["digest"].as_str().unwrap().to_owned();
    let ran = fx.run(&["authorize", &id, "--seen", &digest, "--say", "Que corra.", "--run"]);
    assert_eq!(ran.status, 0, "{ran:?}");
    assert_eq!(fx.events(&format!("task-{id}")).last().unwrap()["kind"], "task-verified");
    id
}

/// The digest of what an acceptance of `id` binds, as `status` shows it (REQ-GATE-7, D-086 point 2).
pub fn accepting(fx: &Fx, id: &str) -> String {
    let doc = fx.run(&["status", id, "--json"]).doc();
    doc["accepting"]["digest"].as_str().unwrap_or_else(|| panic!("nothing to accept: {doc}")).to_owned()
}

/// A product repository with one commit, a licence, the maestro `ana`'s key and Git signing with it.
pub fn product(name: &str) -> Fx {
    let base = tmp(name);
    let (root, home, keys) = (base.join("product"), base.join("home"), base.join("keys"));
    for d in [&root, &home, &keys] {
        std::fs::create_dir_all(d).unwrap();
    }
    let fx = Fx { domain: root.join(".brewstillery"), root, home, keys, path: None };
    for who in ["ana", "stranger"] {
        let key = fx.keys.join(who);
        fx.program("ssh-keygen", &["-q", "-t", "ed25519", "-N", "", "-C", who, "-f", key.to_str().unwrap()]);
    }
    std::fs::write(fx.root.join("README.md"), "product\n").unwrap();
    std::fs::write(fx.root.join("LICENSE"), "MIT\n").unwrap();
    fx.git(&["init", "-q", "-b", "main"]);
    for (k, v) in [("user.name", "Fixture"), ("user.email", "fixture@example.invalid"), ("commit.gpgsign", "false")] {
        fx.git(&["config", k, v]);
    }
    fx.git(&["config", "user.signingkey", fx.keys.join("ana.pub").to_str().unwrap()]);
    fx.git(&["config", "gpg.format", "ssh"]);
    // The person's own identity, which a repository `apply` makes for the domain takes.
    std::fs::write(fx.home.join(".gitconfig"), "[user]\n\tname = Ana\n\temail = ana@example.invalid\n").unwrap();
    fx.commit("product");
    fx
}

/// A numbered item of a fixture's fermento: its number and its text, the passage an answer gives as its idea (formula
/// 1e point 3). An item runs, outside fences, to the next item or heading, without its trailing blank lines.
#[derive(Debug, Clone)]
pub struct Idea {
    pub number: u32,
    pub text: String,
}

/// The numbered items of a maintainer's part `input`, as an integrator reads the fixtures' ideas.
pub fn ideas_in(input: &str) -> Vec<Idea> {
    let all: Vec<&str> = input.lines().collect();
    let fenced = fabrewk_core::fermento::fenced(&all);
    let number = |l: &str| -> Option<u32> {
        let digits = l.bytes().take_while(u8::is_ascii_digit).count();
        let rest = l[digits..].strip_prefix('.')?;
        (digits > 0 && rest.chars().next().is_none_or(|c| c == ' ' || c == '\t')).then(|| l[..digits].parse().ok())?
    };
    let (mut out, mut open): (Vec<Idea>, Option<(u32, Vec<&str>)>) = (Vec::new(), None);
    let close = |open: &mut Option<(u32, Vec<&str>)>, out: &mut Vec<Idea>| {
        if let Some((number, mut text)) = open.take() {
            while text.last().is_some_and(|l| l.trim().is_empty()) {
                text.pop();
            }
            out.push(Idea { number, text: text.join("\n") });
        }
    };
    for (i, line) in all.iter().enumerate() {
        if !fenced[i] && (line.starts_with('#') || number(line).is_some()) {
            close(&mut open, &mut out);
            open = number(line).map(|n| (n, vec![*line]));
        } else if let Some((_, text)) = &mut open {
            text.push(line);
        }
    }
    close(&mut open, &mut out);
    out
}
