//! What Fabrewk detects of the machine itself, and the limits of a heavy run derived from it (formula 1h point 3;
//! alambique 6.51). Each value is read where the system keeps it, at the command's start, in memory: the memory (total
//! and available), the cores this process may use, the free space where the repository and the temporary folder
//! live, the file system that holds the repository, whether the temporary folder is held in memory, whether a snapshot
//! configuration covers the subvolume that holds the repository, and, on btrfs, its unallocated space and the space
//! free inside its data and metadata. A value that cannot be read is none, with why; nothing is guessed. The private
//! folder keeps only what detection cannot find, and a limit it declares can only lower the one derived here.
//!
//! What is read the same on every system is here; what each system keeps in its own place is read by that system's
//! module (alambique 6.46; the formula's projected platforms, point 7). Linux's is the only one yet: on another
//! system each value it would read is none, saying so.

use crate::settings::{Effective, Val};
use serde_json::{Value, json};
use std::ffi::OsStr;
use std::path::Path;
use std::process::{Command, Stdio};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
use linux as system;

/// The readers of a system Fabrewk has no readers of its own for yet: the file system that holds the repository from
/// `mount`'s listing (formula projected point 7), each other value none, with why. Built on Linux for its tests.
#[cfg(any(test, not(target_os = "linux")))]
#[cfg_attr(target_os = "linux", allow(dead_code))]
mod other {
    use super::{Detected, Machine};
    use serde_json::json;
    use std::{ffi::OsStr, path::Path, process::Command, process::Stdio};

    const UNREAD: &str = "not yet detected on this system";
    pub const MEMORY: &str = "no reader on this system";
    pub const CORES: &str = "available_parallelism";

    pub fn memory() -> [Result<u64, String>; 2] {
        [Err(UNREAD.into()), Err(UNREAD.into())]
    }

    pub fn read(m: &mut Machine, root: &Path, _: &Path, path: Option<&OsStr>, _: Result<u64, String>) {
        let fstype = root.canonicalize().map_err(|e| format!("the repository: {}", e.kind())).and_then(|at| {
            let mount = crate::detect::search(path, "mount").ok_or("mount is not in PATH")?;
            let mut run = Command::new(mount);
            run.env_clear().env("LC_ALL", "C").stdin(Stdio::null()).stderr(Stdio::null());
            let out = run.output().map_err(|e| format!("mount: {}", e.kind()))?;
            // A listing cut short by a failure is no listing (F1H-40).
            out.status.success().then_some(()).ok_or("mount could not list the mounts")?;
            mounted(&String::from_utf8_lossy(&out.stdout), &at).ok_or_else(|| "no mount holds the repository".into())
        });
        m.values.push(Detected { name: "disk.repositoryFileSystem", value: fstype.map(|t| json!(t)), how: "mount" });
        for name in ["temporary.inMemory", "snapshots.repository"] {
            m.values.push(Detected { name, value: Err(UNREAD.into()), how: MEMORY });
        }
    }

    /// The type of the mount that holds `at` in a listing as macOS and the BSDs print it, `<source> on <point>
    /// (<type>, <options>)`: the last listed whose point is its longest prefix. A source may hold ` on ` too: each place
    /// the point may start is tried (F1H-38).
    pub fn mounted(listing: &str, at: &Path) -> Option<String> {
        let mut best: Option<(usize, String)> = None;
        let rows = listing.lines().filter_map(|l| Some((l, l.rsplit_once(" (")?)));
        let points = rows.flat_map(|(l, (_, kind))| l.match_indices(" on ").map(move |(i, _)| (&l[i + 4..], kind)));
        for (point, kind) in points.map(|(p, kind)| (p.rsplit_once(" (").map_or(p, |(p, _)| p), kind)) {
            let kind = kind.split([',', ')']).next().unwrap_or_default().trim();
            if !kind.is_empty() && at.starts_with(point) && best.as_ref().is_none_or(|(n, _)| point.len() >= *n) {
                best = Some((point.len(), kind.to_owned()));
            }
        }
        best.map(|(_, kind)| kind)
    }
}
#[cfg(not(target_os = "linux"))]
use other as system;
/// The kinds of heavy run, each with its limits in the private folder (`host.runs.<kind>.*`).
pub const RUNS: [&str; 4] = ["suite", "build", "mutation", "review"];

/// A heavy run's limits, as `host.runs.<kind>.<name>` declares them: its memory, its build jobs, how many run at once,
/// its time limits, and the memory each of its processes may map.
pub const LIMITS: [&str; 7] =
    ["memoryMegabytes", "jobs", "parallel", "minutes", "testSeconds", "buildSeconds", "processMegabytes"];

/// One value detected: its name, the value or why there is none, and how it was read.
#[derive(Debug, Clone, PartialEq)]
pub struct Detected {
    pub name: &'static str,
    pub value: Result<Value, String>,
    pub how: &'static str,
}

/// What was detected, and when.
#[derive(Debug, Clone)]
pub struct Machine {
    pub at: String,
    pub values: Vec<Detected>,
}

impl Machine {
    /// A detected count, if it was detected.
    pub fn count(&self, name: &str) -> Option<u64> {
        self.values.iter().find(|d| d.name == name)?.value.as_ref().ok()?.as_u64()
    }

    /// Each value as `--json` gives it.
    pub fn doc(&self) -> Value {
        let values: Vec<Value> = self
            .values
            .iter()
            .map(|d| match &d.value {
                Ok(v) => json!({"name": d.name, "value": v, "how": d.how, "at": self.at, "why": null}),
                Err(why) => json!({"name": d.name, "value": null, "how": d.how, "at": self.at, "why": why}),
            })
            .collect();
        json!(values)
    }
}

/// What can be read cheaply, which every limit needs: the memory and the cores.
pub fn detect_core() -> Machine {
    let [total, available] = system::memory().map(|r| r.map(|mb| json!(mb)));
    let cores = count(std::thread::available_parallelism());
    Machine {
        at: crate::record::now_utc(),
        values: vec![
            Detected { name: "memory.totalMegabytes", value: total, how: system::MEMORY },
            Detected { name: "memory.availableMegabytes", value: available, how: system::MEMORY },
            Detected { name: "cores", value: cores, how: system::CORES },
        ],
    }
}

/// Everything detection reads, for the repository at `root` and the temporary folder `tmp`, with `df` as detection
/// found it and `path` to look for `snapper` in.
pub fn detect(root: &Path, tmp: &Path, df: Option<&Path>, path: Option<&OsStr>) -> Machine {
    let mut m = detect_core();
    let df = |dir: &Path| -> Result<Vec<u8>, String> {
        let df = df.ok_or("df is not present")?;
        let out = Command::new(df)
            .arg("-Pk")
            .arg("--")
            .arg(dir)
            .env_clear()
            .env("LC_ALL", "C")
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .map_err(|e| format!("df: {}", e.kind()))?;
        out.status.success().then_some(out.stdout).ok_or_else(|| "df could not say how much space is free".to_owned())
    };
    let repository = df(root);
    let free = |out| megabytes_free(out).map(|mb| json!(mb));
    m.values.push(Detected { name: "disk.repositoryFreeMegabytes", value: free(&repository), how: "df -Pk" });
    m.values.push(Detected { name: "disk.temporaryFreeMegabytes", value: free(&df(tmp)), how: "df -Pk" });
    // The repository's file system's size, as statfs gives it: btrfs's unallocated space is read from it (F1H-2).
    system::read(&mut m, root, tmp, path, size(&repository));
    m
}

/// The cores `available_parallelism` counts, or why none, said by the error's kind, never the system's raw text.
fn count(cores: std::io::Result<std::num::NonZeroUsize>) -> Result<Value, String> {
    cores.map(|n| json!(n.get())).map_err(|e| format!("available_parallelism: {}", e.kind()))
}

/// A figure of `df -Pk`'s output `out`, in kilobytes: its free space with `back` 1, its size with 3.
fn kilobytes(out: &Result<Vec<u8>, String>, back: usize) -> Result<u64, String> {
    let kb = crate::candidate::column(out.as_ref().map_err(String::clone)?, back);
    kb.ok_or_else(|| "df could not say how much space is free".to_owned())
}

/// The free space `df -Pk`'s output `out` gives, in megabytes: read from kilobytes, never through bytes (F1H-28).
fn megabytes_free(out: &Result<Vec<u8>, String>) -> Result<u64, String> {
    kilobytes(out, 1).map(|kb| kb / 1024)
}

/// The file system's size in bytes, as `df -Pk`'s output `out` gives it; none when it is beyond a count of bytes
/// (F1H-28).
fn size(out: &Result<Vec<u8>, String>) -> Result<u64, String> {
    kilobytes(out, 3)?.checked_mul(1024).ok_or_else(|| "df gave a size beyond a count of bytes".to_owned())
}

/// One limit of a heavy run: its value, where it comes from (`detected`, `declared`, `lowered` when a declared value
/// above the detected one was lowered to it, or `none`), and both values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Limit {
    pub run: &'static str,
    pub name: &'static str,
    pub value: Option<u64>,
    pub source: &'static str,
    pub detected: Option<u64>,
    pub declared: Option<u64>,
}

/// Every heavy run's limits. What is derived: half the total memory for a run, so that the person's session keeps
/// the other half; the cores for its jobs; as many at once as that half holds runs of its memory; and its memory for
/// each of its processes. A time limit is only declared. A declared value above the derived one is lowered to it.
pub fn limits(m: &Machine, eff: &Effective) -> Vec<Limit> {
    let declared = |run: &str, name: &str| match eff.values.get(&format!("host.runs.{run}.{name}")) {
        Some((Val::Int(n), _)) => u64::try_from(*n).ok(),
        _ => None,
    };
    let half = m.count("memory.totalMegabytes").map(|t| t / 2);
    let mut out = Vec::new();
    for run in RUNS {
        let mut memory = None;
        for name in LIMITS {
            let detected = match name {
                "memoryMegabytes" => half,
                "jobs" => m.count("cores"),
                "parallel" => half.zip(memory).map(|(h, r): (u64, u64)| (h / r.max(1)).max(1)),
                "processMegabytes" => memory,
                _ => None,
            };
            let declared = declared(run, name);
            let (value, source) = match (detected, declared) {
                (Some(d), Some(x)) if x > d => (Some(d), "lowered"),
                (_, Some(x)) => (Some(x), "declared"),
                (Some(d), None) => (Some(d), "detected"),
                (None, None) => (None, "none"),
            };
            if name == "memoryMegabytes" {
                memory = value;
            }
            out.push(Limit { run, name, value, source, detected, declared });
        }
    }
    out
}

/// A run's limit, if it has one.
pub fn limit(limits: &[Limit], run: &str, name: &str) -> Option<u64> {
    limits.iter().find(|l| l.run == run && l.name == name)?.value
}

#[cfg(test)]
mod tests {
    /// df's figures are read in kilobytes and given in bytes: the size btrfs's unallocated space is read from among
    /// them (F1H-2).
    /// Another system's reader gives the file system that holds the repository from `mount`'s listing, each other value
    /// none with why (formula projected point 7; F1H-35).
    #[test]
    fn another_system_s_file_system_is_read_from_its_mount_listing() {
        use super::other::{mounted, read};
        use std::path::Path;
        let listing = "/dev/disk3s1s1 on / (apfs, sealed, local, read-only, journaled)\n\
                       /dev/disk3s5 on /System/Volumes/Data (apfs, local, journaled, nobrowse)\n\
                       /dev/disk4s1 on /Volumes/My Disk (msdos, local, nodev, nosuid)\nnot a mount line\n\
                       /srv/Build on Disk on /mnt/checkout (nullfs, local)\n";
        assert_eq!(mounted(listing, Path::new("/Users/x")), Some("apfs".into()));
        assert_eq!(mounted(listing, Path::new("/Volumes/My Disk/r")), Some("msdos".into()));
        assert_eq!(mounted(listing, Path::new("/Volumes/My")), Some("apfs".into()));
        assert_eq!(mounted(listing, Path::new("/mnt/checkout/project")), Some("nullfs".into()));
        assert_eq!(mounted("", Path::new("/")), None);
        let bin = std::env::temp_dir().join(format!("fabrewk-mount-{}", std::process::id()));
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::write(bin.join("mount"), format!("#!/bin/sh\nprintf '%s' '{listing}'\n")).unwrap();
        std::fs::set_permissions(bin.join("mount"), std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
        let shown = |path: Option<&std::ffi::OsStr>| {
            let mut m = Machine { at: String::new(), values: Vec::new() };
            read(&mut m, Path::new("/"), Path::new("/"), path, Ok(0));
            m.values.into_iter().map(|d| (d.name, d.value)).collect::<Vec<_>>()
        };
        let none = Err("not yet detected on this system".to_owned());
        let found = shown(Some(bin.as_os_str()));
        assert_eq!(
            found,
            [
                ("disk.repositoryFileSystem", Ok(json!("apfs"))),
                ("temporary.inMemory", none.clone()),
                ("snapshots.repository", none.clone())
            ]
        );
        assert_eq!(shown(Some(std::ffi::OsStr::new(""))).remove(0).1, Err("mount is not in PATH".to_owned()));
        // A listing a failed mount printed is none, with why (F1H-40).
        std::fs::write(bin.join("mount"), format!("#!/bin/sh\nprintf '%s' '{listing}'\nexit 1\n")).unwrap();
        let failed = shown(Some(bin.as_os_str())).remove(0).1;
        std::fs::remove_dir_all(&bin).unwrap();
        assert_eq!(failed, Err("mount could not list the mounts".to_owned()));
    }

    #[test]
    fn why_the_cores_are_none_is_the_error_s_kind() {
        let n = std::num::NonZeroUsize::new(4).unwrap();
        assert_eq!(super::count(Ok(n)), Ok(serde_json::json!(4)));
        let why = super::count(Err(std::io::Error::from_raw_os_error(1))).unwrap_err();
        assert!(why.starts_with("available_parallelism: ") && !why.contains("os error"), "{why}");
    }

    #[test]
    fn df_figures_are_given_in_bytes() {
        let out =
            Ok(b"Filesystem 1024-blocks Used Available Capacity Mounted on\n/dev/x 3000 1000 2000 34% /\n".to_vec());
        assert_eq!((super::kilobytes(&out, 1), super::size(&out)), (Ok(2000), Ok(3000 * 1024)));
        let none = Err("df could not say how much space is free".to_owned());
        assert_eq!(super::size(&Ok(b"Filesystem\n".to_vec())), none);
        assert_eq!(super::size(&Err("df: not found".to_owned())), Err("df: not found".to_owned()));
        // A figure beyond a count of bytes is none, never wrapped; free space is read in kilobytes, whole (F1H-28).
        let huge = b"Filesystem 1024-blocks Used Available Capacity Mounted on\n/dev/x 18014398509481984 0 18014398509481984 0% /\n";
        let huge = Ok(huge.to_vec());
        assert_eq!(super::size(&huge), Err("df gave a size beyond a count of bytes".to_owned()));
        assert_eq!(super::megabytes_free(&huge), Ok(17592186044416));
        assert_eq!(super::megabytes_free(&out), Ok(1));
    }

    use super::*;

    #[test]
    fn a_declared_limit_only_lowers_the_derived_one() {
        let m = Machine {
            at: "2026-12-01T00:00:00Z".into(),
            values: vec![
                Detected { name: "memory.totalMegabytes", value: Ok(json!(8000)), how: "" },
                Detected { name: "cores", value: Ok(json!(8)), how: "" },
            ],
        };
        let mut eff = Effective { values: Default::default(), widened: vec![] };
        let mut set = |k: &str, n| {
            eff.values.insert(format!("host.runs.{k}"), (Val::Int(n), crate::settings::Source::Declared));
        };
        set("suite.memoryMegabytes", 2000);
        set("suite.jobs", 64);
        set("mutation.processMegabytes", 9000);
        set("mutation.testSeconds", 400);
        set("review.jobs", 8);
        let all = limits(&m, &eff);
        let get = |run, name| all.iter().find(|l| l.run == run && l.name == name).map(|l| (l.value, l.source));
        assert_eq!(get("suite", "memoryMegabytes"), Some((Some(2000), "declared")));
        assert_eq!(get("suite", "jobs"), Some((Some(8), "lowered")));
        assert_eq!(get("suite", "parallel"), Some((Some(2), "detected")));
        assert_eq!(get("build", "memoryMegabytes"), Some((Some(4000), "detected")));
        assert_eq!(get("build", "parallel"), Some((Some(1), "detected")));
        assert_eq!(get("mutation", "processMegabytes"), Some((Some(4000), "lowered")));
        assert_eq!(get("mutation", "testSeconds"), Some((Some(400), "declared")));
        assert_eq!(get("review", "minutes"), Some((None, "none")));
        // A declared limit equal to the derived one is the declared one.
        assert_eq!(get("review", "jobs"), Some((Some(8), "declared")));
        assert_eq!((limit(&all, "suite", "jobs"), limit(&all, "build", "jobs")), (Some(8), Some(8)));
        assert_eq!((limit(&all, "mutation", "testSeconds"), limit(&all, "review", "minutes")), (Some(400), None));
        assert_eq!(limit(&all, "suite", "nothing"), None);
        let blind = Machine { at: m.at.clone(), values: vec![] };
        let all = limits(&blind, &eff);
        assert!(
            all.iter().any(|l| l.run == "suite" && l.name == "jobs" && l.value == Some(64) && l.source == "declared")
        );
    }
}
