//! The machine's data (formula 1h point 3; alambique 6.51): what Fabrewk detects of the machine, shown by `config`,
//! `check` and `status` with how and when; each heavy run's limits derived from it, a declared one only lowering them;
//! a private folder that still holds `host.notes` reported; and the machine's file written by Fabrewk alone, when a
//! maestro confirms it with a signed move.

mod common;

use common::*;
use fabrewk_core::record::Sign;
use serde_json::{Value, json};
use std::fs;
use std::os::unix::fs::PermissionsExt;

const DETECTED: [&str; 8] = [
    "memory.totalMegabytes",
    "memory.availableMegabytes",
    "cores",
    "disk.repositoryFreeMegabytes",
    "disk.temporaryFreeMegabytes",
    "disk.repositoryFileSystem",
    "temporary.inMemory",
    "snapshots.repository",
];

/// btrfs's figures, which detection gives only when the repository's file system is btrfs.
const BTRFS: [&str; 3] = ["btrfs.unallocatedMegabytes", "btrfs.dataFreeMegabytes", "btrfs.metadataFreeMegabytes"];

fn machine_file(fx: &Fx, text: &str) {
    fs::create_dir_all(fx.folder()).unwrap();
    fs::set_permissions(fx.folder(), fs::Permissions::from_mode(0o700)).unwrap();
    fs::write(fx.folder().join("machine.toml"), text).unwrap();
}

fn limit<'a>(host: &'a Value, run: &str, name: &str) -> &'a Value {
    let all = host["limits"].as_array().unwrap();
    all.iter().find(|l| l["kind"] == run && l["name"] == name).unwrap_or_else(|| panic!("{run}.{name}: {host}"))
}

fn codes(fx: &Fx) -> Vec<(String, String)> {
    let doc = fx.run(&["check", "--json"]).doc();
    let all = doc["findings"].as_array().unwrap().iter();
    all.map(|f| (f["code"].as_str().unwrap().to_owned(), f["detail"].as_str().unwrap_or_default().to_owned())).collect()
}

#[test]
fn formula_1h_3_each_value_is_detected_with_how_and_when_and_a_declared_limit_only_lowers() {
    let fx = Fx::new("machine-detected", "published");
    // A limit declared far above what the machine has, one below it, and a time limit, which is only declared.
    machine_file(
        &fx,
        "[host.runs.suite]\nmemoryMegabytes = 100000000\njobs = 100000\n\n[host.runs.mutation]\njobs = 1\ntestSeconds = 400\n",
    );
    let doc = fx.run(&["config", "--json"]).doc();
    assert_eq!(doc["schema"], "fabrewk.config/6");
    let host = &doc["host"];
    let at = host["at"].as_str().unwrap();
    assert!(fabrewk_core::record::is_utc_timestamp(at), "{host}");
    let values = host["values"].as_array().unwrap();
    let names: Vec<&str> = values.iter().map(|v| v["name"].as_str().unwrap()).collect();
    let fs = values.iter().find(|v| v["name"] == "disk.repositoryFileSystem").unwrap()["value"].clone();
    // The file system is read on any Linux; btrfs's figures follow only on btrfs.
    assert!(fs.as_str().is_some_and(|f| !f.is_empty()), "{host}");
    let btrfs: &[&str] = if fs == "btrfs" { &BTRFS } else { &[] };
    assert_eq!(names, [&DETECTED[..], btrfs].concat());
    for v in values {
        // Each one detected, or none with why; with how and when, never made up.
        assert!(v["how"].as_str().is_some_and(|h| !h.is_empty()) && v["at"] == at, "{v}");
        assert!(v["value"].is_null() != v["why"].is_null(), "{v}");
        // Why one is none is said in words, never as the system's raw error.
        assert!(!v["why"].as_str().unwrap_or_default().contains("os error"), "{v}");
    }
    // Nor with a path of the machine: a temporary folder that is not there is named as such (F1H-3).
    let gone = fx.home.join("no-such-tmp");
    let doc = fx.run_env(&["check", "--json"], &[("TMPDIR", gone.to_str().unwrap())]).doc();
    let all = doc["host"]["values"].as_array().unwrap();
    let v = all.iter().find(|v| v["name"] == "temporary.inMemory").unwrap();
    assert!(v["why"].as_str().is_some_and(|w| w.contains("the temporary folder") && !w.contains("no-such-tmp")), "{v}");
    let value = |name: &str| values.iter().find(|v| v["name"] == name).unwrap()["value"].clone();
    // This machine's memory and cores are read where Linux keeps them.
    let total = value("memory.totalMegabytes").as_u64().unwrap();
    let cores = value("cores").as_u64().unwrap();
    assert!(total > 0 && cores > 0 && value("memory.availableMegabytes").as_u64().unwrap() <= total, "{host}");
    assert!(value("temporary.inMemory").is_boolean() && value("disk.repositoryFreeMegabytes").is_u64(), "{host}");
    // Lowered to what is detected, kept when below it, and only declared when nothing derives it.
    assert_eq!(
        limit(host, "suite", "memoryMegabytes"),
        &json!({"kind": "suite", "name": "memoryMegabytes", "value": total / 2, "source": "lowered", "detected": total / 2, "declared": 100000000})
    );
    assert_eq!(limit(host, "suite", "jobs")["value"], json!(cores));
    assert_eq!(limit(host, "suite", "jobs")["source"], "lowered");
    assert_eq!(
        (limit(host, "mutation", "jobs")["value"].clone(), limit(host, "mutation", "jobs")["source"].clone()),
        (json!(1), json!("declared"))
    );
    assert_eq!(limit(host, "build", "jobs")["source"], "detected");
    assert_eq!(limit(host, "build", "parallel")["value"], json!(1));
    assert_eq!(limit(host, "mutation", "testSeconds")["value"], json!(400));
    assert_eq!(limit(host, "review", "minutes")["source"], "none");
    // The same, shown by check and status, and in the person's words.
    for (args, schema) in [(["check", "--json"], "fabrewk.check/4"), (["status", "--json"], "fabrewk.status/7")] {
        let doc = fx.run(&args).doc();
        assert_eq!(doc["schema"], schema);
        let shown: Vec<&Value> = doc["host"]["values"].as_array().unwrap().iter().map(|v| &v["name"]).collect();
        assert_eq!(shown, values.iter().map(|v| &v["name"]).collect::<Vec<_>>(), "{doc}");
        assert_eq!(limit(&doc["host"], "suite", "jobs")["source"], "lowered");
    }
    let text = fx.run(&["config"]).stdout;
    assert!(text.contains("Lo que Fabrewk detecta de este equipo") && text.contains("(/proc/meminfo)"), "{text}");
    // A count of megabytes says so, another count does not; each run's line holds its own limits only.
    assert!(text.contains(&format!("  memoria total: {total} MB (/proc/meminfo)\n")), "{text}");
    assert!(text.contains(&format!("  núcleos: {cores} (")), "{text}");
    // A file system is named as it is, never as a snapshot configuration.
    let fs = format!("  sistema de archivos que tiene el repositorio: {} (", fs.as_str().unwrap());
    assert!(text.contains(&fs), "{text}");
    let line = |run: &str| text.lines().find(|l| l.starts_with(&format!("  {run}: "))).unwrap().to_owned();
    assert!(line("mutación").contains("400 s por prueba") && !line("suite").contains("s por prueba"), "{text}");
    assert!(!line("revisión").contains("minutos"), "{text}");
    assert!(text.contains("declarado 100000, bajado a lo detectado"), "{text}");
    assert!(fx.run(&["check"]).stdout.contains("memoria total"));
    // A kind of run Fabrewk does not know is refused, as an unknown key is.
    machine_file(&fx, "[host.runs.nightly]\njobs = 1\n");
    let ran = fx.run(&["config", "--json"]);
    assert!(
        ran.status != 0 && ran.stdout.contains("SETTINGS_INVALID") && ran.stdout.contains("host.runs.nightly"),
        "{ran:?}"
    );
}

#[test]
fn formula_1h_3_a_folder_with_notes_is_reported_and_fabrewk_writes_it_on_the_maestros_signed_confirmation() {
    let fx = Fx::new("machine-confirmed", "published");
    let old = "[host]\nmemoryMegabytes = 2048\njobs = 2\nnotes = [\"One heavy job at a time.\", \"ghp_0123456789abcdefABCDEF\"]\n";
    machine_file(&fx, old);
    // The retired keys count for nothing, and check says what each becomes; config still reads.
    let found = codes(&fx);
    let retired: Vec<&(String, String)> = found.iter().filter(|(c, _)| c == "MACHINE_KEY_RETIRED").collect();
    assert_eq!(retired.len(), 3, "{found:?}");
    let notes = retired.iter().find(|(_, d)| d.starts_with("host.notes")).unwrap();
    // A note's text is never shown: it may hold anything, a credential too (F1H-5).
    assert!(
        notes.1.contains("2 values, not shown")
            && !notes.1.contains("One heavy")
            && !notes.1.contains("ghp_")
            && notes.1.contains("host.runs.")
            && notes.1.contains("verify-part"),
        "{notes:?}"
    );
    assert!(found.iter().any(|(c, d)| c == "MACHINE_UNCONFIRMED" && d == "no maestro has confirmed it"), "{found:?}");
    let doc = fx.run(&["check", "--json"]).doc();
    assert_eq!((doc["errors"].clone(), doc["warnings"].clone()), (json!(0), json!(4)), "{doc}");
    let config = fx.run(&["config", "--json"]).doc();
    assert!(!config["values"].as_array().unwrap().iter().any(|v| v["key"].as_str().unwrap().starts_with("host.")));
    assert_eq!(limit(&config["host"], "suite", "jobs")["source"], "detected");
    // The integrator's proposal, outside the repository: shown with what it changes, written only with the words.
    let proposed = fx.home.join("machine.proposed.toml");
    let new =
        "[host]\nreads = [\".cargo/registry=/srv/registry\"]\n\n[host.runs.suite]\nmemoryMegabytes = 2048\njobs = 2\n";
    fs::write(&proposed, new).unwrap();
    let file = proposed.to_str().unwrap();
    let before = fs::read(fx.folder().join("machine.toml")).unwrap();
    let shown = fx.run(&["machine", file, "--json"]);
    assert_eq!(shown.status, 0, "{shown:?}");
    let doc = shown.doc();
    assert_eq!((doc["schema"].clone(), doc["written"].clone()), (json!("fabrewk.machine/1"), json!(false)));
    let changes: Vec<(String, String)> = doc["changes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| (c["change"].as_str().unwrap().into(), c["key"].as_str().unwrap().into()))
        .collect();
    for (how, key) in [
        ("added", "host.reads"),
        ("added", "host.runs.suite.memoryMegabytes"),
        ("added", "host.runs.suite.jobs"),
        ("retired", "host.notes"),
        ("retired", "host.jobs"),
    ] {
        assert!(changes.contains(&(how.into(), key.into())), "{how} {key}: {changes:?}");
    }
    assert_eq!(fs::read(fx.folder().join("machine.toml")).unwrap(), before);
    assert!(!fx.folder().join("machine.confirmation").exists());
    let text = fx.run(&["machine", file]).stdout;
    assert!(text.contains("host.notes = […, …] (retirada, se descarta)") && !text.contains("ghp_"), "{text}");
    assert!(text.contains("No se escribió nada") && text.contains("Una clave que ya no vale"), "{text}");
    // Without words it only shows: the synopsis says the words may be left out (F1H-12).
    let help = fx.run(&["machine", "--help"]).stdout;
    assert!(help.contains("fabrewk machine <file> [--say <words>]"), "{help}");
    assert!(!text.contains(&fabrewk_core::cli::say("es", "internal.missing", &[])), "{text}");
    // A proposal that still holds a retired key is refused, with nothing written.
    let notes = fx.home.join("machine.notes.toml");
    fs::write(&notes, "[host]\nnotes = [\"x\"]\n").unwrap();
    let ran = fx.run(&["machine", notes.to_str().unwrap(), "--say", "Confirmo los datos.", "--json"]);
    assert!(ran.status != 0 && ran.stdout.contains("SETTINGS_INVALID") && ran.stdout.contains("host.notes"), "{ran:?}");
    // A key not in its own form is refused, as its consumers could not use it (F1H-6).
    for bad in [
        "[host]\nreads = [\"missing-equals\"]\n",
        "[host]\nreads = [\".cargo/registry=relative/path\"]\n",
        "[host]\nreads = [\"../up=/srv/registry\"]\n",
        "[host]\nreads = [\".cargo/registry=/srv/a\\u0000b\"]\n",
        "[host]\nenvironment = [\"missing-equals\"]\n",
        "[host]\nenvironment = [\"1X=a\"]\n",
        "[host]\nenvironment = [\"A-B=a\"]\n",
        "[host]\nenvironment = [\"RUST_LOG=debug\\u0000trace\"]\n",
        "[host]\nscope = [\"true\", \"x\\u0000y\"]\n",
        "[host.cleanup.c]\ncommand = [\"true\", \"x\\u0000y\"]\nby = \"agent\"\n",
        "[host.runs.suite]\njobs = 0\n",
    ] {
        fs::write(&notes, bad).unwrap();
        let ran = fx.run(&["machine", notes.to_str().unwrap(), "--json"]);
        assert!(ran.status != 0 && ran.stdout.contains("not in the key's form"), "{bad}: {ran:?}");
    }
    // A name of letters, digits and underscores is in the form.
    fs::write(&notes, "[host]\nenvironment = [\"RUST_LOG_STYLE2=never\"]\n").unwrap();
    let ran = fx.run(&["machine", notes.to_str().unwrap(), "--json"]);
    assert_eq!(ran.status, 0, "{ran:?}");
    // A machine's file that no longer reads, as a later binary's form makes it, is replaced by one that does (F1H-33).
    let kept = fs::read(fx.folder().join("machine.toml")).unwrap();
    fs::write(fx.folder().join("machine.toml"), "[host]\nenvironment = [\"RUST_LOG=debug\\u0000trace\"]\n").unwrap();
    let ran = fx.run(&["machine", notes.to_str().unwrap(), "--json"]);
    assert_eq!((ran.status, ran.doc()["written"].clone()), (0, json!(false)), "{ran:?}");
    assert_eq!(ran.doc()["changes"][0], json!({"change": "unread", "key": "machine.toml", "value": ""}), "{ran:?}");
    // An empty proposal still says the file there is replaced, never that nothing changes (F1H-39).
    fs::write(&notes, "[host]\n").unwrap();
    let text = fx.run(&["machine", notes.to_str().unwrap()]).stdout;
    assert!(text.contains("machine.toml ya no se lee: se reemplaza entero") && !text.contains("Nada cambia"), "{text}");
    fs::write(fx.folder().join("machine.toml"), kept).unwrap();
    // The maestro's words: the file written with its confirmation, signed by their key.
    let ran =
        fx.run(&["machine", file, "--say", "Confirmo los datos de este equipo.", "--say-lang", "es-MX", "--json"]);
    assert_eq!(ran.status, 0, "{ran:?}");
    assert_eq!(ran.doc()["written"], json!(true));
    assert_eq!(fs::read_to_string(fx.folder().join("machine.toml")).unwrap(), new);
    let mode = |p: &str| fs::metadata(fx.folder().join(p)).unwrap().permissions().mode() & 0o777;
    assert_eq!(
        (mode("machine.toml"), mode("machine.confirmation"), mode("machine.confirmation.sig")),
        (0o600, 0o600, 0o600)
    );
    let confirmation: Value =
        serde_json::from_slice(&fs::read(fx.folder().join("machine.confirmation")).unwrap()).unwrap();
    assert_eq!(confirmation["say"], json!({"text": "Confirmo los datos de este equipo.", "lang": "es-MX"}));
    assert_eq!(confirmation["actor"], json!({"kind": "person", "alias": "xel", "role": "maestro"}));
    assert_eq!(confirmation["digest"], json!(fabrewk_core::record::sha256_hex(new.as_bytes())));
    assert_eq!(confirmation["replaces"], json!(fabrewk_core::record::sha256_hex(&before)));
    // Nothing of it reaches the project's record or the repository.
    assert_eq!(fx.git(&["status", "--porcelain"]), "");
    assert!(!fx.events("project").iter().any(|e| e.to_string().contains("machine")));
    assert!(codes(&fx).is_empty(), "{:?}", codes(&fx));
    let config = fx.run(&["config", "--json"]).doc();
    assert_eq!(limit(&config["host"], "suite", "jobs")["value"], json!(2));
    // A key changed, one removed and one kept, as the next proposal shows them.
    let next = fx.home.join("machine.next.toml");
    fs::write(&next, "[host.runs.suite]\nmemoryMegabytes = 2048\njobs = 3\n").unwrap();
    let doc = fx.run(&["machine", next.to_str().unwrap(), "--json"]).doc();
    assert_eq!(
        doc["changes"],
        json!([
            {"change": "changed", "key": "host.runs.suite.jobs", "value": "2 → 3"},
            {"change": "removed", "key": "host.reads", "value": "[\".cargo/registry=/srv/registry\"]"}
        ])
    );
    // A file changed by hand, or a confirmation signed by a key that is no maestro's, is reported.
    fs::write(fx.folder().join("machine.toml"), format!("{new}\n[host.runs.build]\njobs = 1\n")).unwrap();
    assert!(codes(&fx).iter().any(|(c, d)| c == "MACHINE_UNCONFIRMED" && d.contains("changed since")));
    // Changed so that it no longer reads, it is still told apart from what was confirmed (F1H-7).
    fs::write(fx.folder().join("machine.toml"), format!("{new}\n[host.runs.build]\njobs = \"x\"\n")).unwrap();
    let found = codes(&fx);
    assert!(found.iter().any(|(c, d)| c == "MACHINE_UNCONFIRMED" && d.contains("changed since")), "{found:?}");
    assert!(found.iter().any(|(c, _)| c == "SETTINGS_INVALID"), "{found:?}");
    fs::write(fx.folder().join("machine.toml"), new).unwrap();
    assert!(codes(&fx).is_empty());
    let payload = fs::read(fx.folder().join("machine.confirmation")).unwrap();
    let sig = fabrewk_core::record::KeySigner(fx.keys.join("stranger")).sign(&payload).unwrap();
    fs::write(fx.folder().join("machine.confirmation.sig"), sig).unwrap();
    assert!(codes(&fx).iter().any(|(c, d)| c == "MACHINE_UNCONFIRMED" && d.contains("no maestro")), "{:?}", codes(&fx));
    // Only a maestro confirms it.
    fx.git(&["config", "user.signingkey", fx.keys.join("stranger.pub").to_str().unwrap()]);
    let ran = fx.run(&["machine", file, "--say", "Confirmo los datos de este equipo.", "--json"]);
    assert!(ran.status != 0 && ran.stdout.contains("ROLE_FORBIDDEN"), "{ran:?}");
}

/// F1H-5: a retired key's value is never shown, a single text included; F1H-14: what is not the private folder's
/// regular file is never opened to tell whether a maestro confirmed it.
#[test]
fn a_retired_text_is_never_shown_and_no_unsafe_private_file_is_opened() {
    let fx = Fx::new("machine-unsafe", "published");
    machine_file(&fx, "[host]\nnotes = \"ghp_scalar0123456789abcdef\"\n");
    let found = codes(&fx);
    let notes = found.iter().find(|(c, d)| c == "MACHINE_KEY_RETIRED" && d.starts_with("host.notes")).unwrap();
    assert!(notes.1.contains("its value not shown") && !notes.1.contains("ghp_"), "{notes:?}");
    let proposed = fx.home.join("machine.proposed.toml");
    fs::write(&proposed, "[host.runs.suite]\njobs = 1\n").unwrap();
    let text = fx.run(&["machine", proposed.to_str().unwrap()]).stdout;
    assert!(text.contains("host.notes = … (retirada") && !text.contains("ghp_"), "{text}");
    assert!(!fx.run(&["machine", proposed.to_str().unwrap(), "--json"]).stdout.contains("ghp_"));
    // Nor a number: no retired value is shown, whatever its type.
    machine_file(&fx, "[host]\nnotes = 987654\n");
    assert!(!fx.run(&["check", "--json"]).stdout.contains("987654"));
    let text = fx.run(&["machine", proposed.to_str().unwrap()]).stdout;
    assert!(text.contains("host.notes = … (retirada") && !text.contains("987654"), "{text}");
    // A folder open to others: its permissions are reported, and the file is not read for its confirmation.
    fs::set_permissions(fx.folder(), fs::Permissions::from_mode(0o755)).unwrap();
    let found = codes(&fx);
    assert!(found.iter().any(|(c, _)| c == "PRIVATE_FOLDER_PERMISSIONS"), "{found:?}");
    assert!(!found.iter().any(|(c, _)| c == "MACHINE_UNCONFIRMED"), "{found:?}");
    // A machine.toml that is a FIFO is reported as no regular file, at once, never waited on.
    fs::set_permissions(fx.folder(), fs::Permissions::from_mode(0o700)).unwrap();
    fs::remove_file(fx.folder().join("machine.toml")).unwrap();
    let fifo = fx.folder().join("machine.toml");
    assert!(std::process::Command::new("mkfifo").arg(&fifo).status().unwrap().success());
    let (tx, rx) = std::sync::mpsc::channel();
    let (root, home, path) = (fx.root.clone(), fx.home.clone(), fx.path.clone());
    std::thread::spawn(move || tx.send(run_in(&root, &home, &["check", "--json"], path.as_deref()).doc()).unwrap());
    let doc = rx.recv_timeout(std::time::Duration::from_secs(60)).expect("check waited on a FIFO");
    let found: Vec<(String, String)> = doc["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| (f["code"].as_str().unwrap().to_owned(), f["detail"].as_str().unwrap_or_default().to_owned()))
        .collect();
    assert!(found.iter().any(|(c, d)| c == "SETTINGS_INVALID" && d.contains("not a regular file")), "{found:?}");
    assert!(!found.iter().any(|(c, _)| c == "MACHINE_UNCONFIRMED"), "{found:?}");
}
