//! What Fabrewk detects of the machine itself, and the limits of a heavy run derived from it (formula 1h point 3;
//! alambique 6.51). Each value is read where the system keeps it, at the command's start, in memory: the memory (total
//! and available), the cores this process may use, the free space where the repository and the temporary folder
//! live, whether the temporary folder is held in memory, whether a snapshot configuration covers the subvolume that
//! holds the repository, and the btrfs file system's unallocated space and the space free inside its data and
//! metadata. A value that cannot be read is none, with why; nothing is guessed. The private folder keeps only what
//! detection cannot find, and a limit it declares can only lower the one derived here.

use crate::settings::{Effective, Val};
use serde_json::{Value, json};
use std::ffi::OsStr;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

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

const MB: u64 = 1024 * 1024;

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
    let meminfo = std::fs::read_to_string("/proc/meminfo").map_err(|e| format!("/proc/meminfo: {}", e.kind()));
    let memory = |field| meminfo.clone().and_then(|t| kilobytes(&t, field).ok_or(format!("no {field} in it")));
    let mb = |r: Result<u64, String>| r.map(|kb| json!(kb / 1024));
    let cores = std::thread::available_parallelism().map(|n| json!(n.get())).map_err(|e| e.to_string());
    Machine {
        at: crate::record::now_utc(),
        values: vec![
            Detected { name: "memory.totalMegabytes", value: mb(memory("MemTotal")), how: "/proc/meminfo" },
            Detected { name: "memory.availableMegabytes", value: mb(memory("MemAvailable")), how: "/proc/meminfo" },
            Detected { name: "cores", value: cores, how: "sched_getaffinity" },
        ],
    }
}

/// Everything detection reads, for the repository at `root` and the temporary folder `tmp`, with `df` as detection
/// found it and `path` to look for `snapper` in.
pub fn detect(root: &Path, tmp: &Path, df: Option<&Path>, path: Option<&OsStr>) -> Machine {
    let mut m = detect_core();
    let free = |dir: &Path| -> Result<Value, String> {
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
        let kb = crate::candidate::available(&out.stdout).filter(|_| out.status.success());
        kb.map(|kb| json!(kb / 1024)).ok_or_else(|| "df could not say how much space is free".to_owned())
    };
    m.values.push(Detected { name: "disk.repositoryFreeMegabytes", value: free(root), how: "df -Pk" });
    m.values.push(Detected { name: "disk.temporaryFreeMegabytes", value: free(tmp), how: "df -Pk" });
    let mounts = std::fs::read_to_string("/proc/self/mounts").map_err(|e| format!("/proc/self/mounts: {}", e.kind()));
    let of = |p: &Path| -> Result<Mount, String> {
        let at = p.canonicalize().map_err(|e| format!("{}: {}", p.display(), e.kind()))?;
        mount_of(mounts.as_deref().map_err(Clone::clone)?, &at)
            .ok_or_else(|| format!("no mount holds {}", at.display()))
    };
    let memory = of(tmp).map(|m| json!(matches!(m.fstype.as_str(), "tmpfs" | "ramfs")));
    m.values.push(Detected { name: "temporary.inMemory", value: memory, how: "/proc/self/mounts" });
    let snapper = crate::detect::search(path, "snapper");
    let covered = subvolume(root).and_then(|sub| {
        let snapper = snapper.as_deref().ok_or("snapper is not in PATH")?;
        let out = Command::new(snapper)
            .args(["--jsonout", "list-configs"])
            .env_clear()
            .env("LC_ALL", "C")
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .map_err(|e| format!("snapper: {}", e.kind()))?;
        let text = String::from_utf8_lossy(&out.stdout);
        let configs = out.status.success().then(|| configs(&text)).flatten();
        let configs = configs.ok_or("snapper could not list its configurations")?;
        let covering = configs.into_iter().find(|(_, s)| Path::new(s).canonicalize().is_ok_and(|s| s == sub));
        Ok(covering.map_or(json!(false), |(name, _)| json!(name)))
    });
    m.values.push(Detected { name: "snapshots.repository", value: covered, how: "snapper --jsonout list-configs" });
    let btrfs = of(root).and_then(|mount| {
        if mount.fstype != "btrfs" {
            return Err(format!("the repository's file system is {}, not btrfs", mount.fstype));
        }
        let device = Path::new(&mount.source).canonicalize().map_err(|e| format!("{}: {}", mount.source, e.kind()))?;
        let name = device.file_name().and_then(OsStr::to_str).ok_or("its device has no name")?.to_owned();
        let fs = std::fs::read_dir("/sys/fs/btrfs").map_err(|e| format!("/sys/fs/btrfs: {}", e.kind()))?;
        let fs = fs.flatten().map(|e| e.path()).find(|p| p.join("devices").join(&name).exists());
        space(&fs.ok_or("no file system of /sys/fs/btrfs holds its device")?)
    });
    let how = "/sys/fs/btrfs";
    for (i, name) in
        ["btrfs.unallocatedMegabytes", "btrfs.dataFreeMegabytes", "btrfs.metadataFreeMegabytes"].into_iter().enumerate()
    {
        m.values.push(Detected { name, value: btrfs.clone().map(|s| json!(s[i] / MB)), how });
    }
    m
}

/// A `/proc/meminfo` field's kibibytes.
pub fn kilobytes(meminfo: &str, field: &str) -> Option<u64> {
    let line = meminfo.lines().find(|l| l.split(':').next() == Some(field))?;
    let mut words = line.split(':').nth(1)?.split_whitespace();
    let n = words.next()?.parse().ok()?;
    matches!(words.next(), Some("kB") | None).then_some(n)
}

/// A mount, as `/proc/self/mounts` lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mount {
    pub source: String,
    pub point: PathBuf,
    pub fstype: String,
}

/// The mount that holds `path` (canonical): the last listed whose point is its longest prefix, as the kernel stacks
/// them. The points' escapes (`\040` for a space) are undone.
pub fn mount_of(mounts: &str, path: &Path) -> Option<Mount> {
    let unescape = |s: &str| {
        let mut out = Vec::new();
        let b = s.as_bytes();
        let mut i = 0;
        while i < b.len() {
            let octal = b.get(i + 1..i + 4).filter(|d| b[i] == b'\\' && d.iter().all(|c| (b'0'..=b'7').contains(c)));
            match octal.and_then(|d| u8::from_str_radix(std::str::from_utf8(d).ok()?, 8).ok()) {
                Some(c) => {
                    out.push(c);
                    i += 4;
                }
                None => {
                    out.push(b[i]);
                    i += 1;
                }
            }
        }
        PathBuf::from(<std::ffi::OsString as std::os::unix::ffi::OsStringExt>::from_vec(out))
    };
    let mut best: Option<Mount> = None;
    for line in mounts.lines() {
        let f: Vec<&str> = line.split(' ').collect();
        if f.len() < 3 {
            continue;
        }
        let point = unescape(f[1]);
        let longer = best.as_ref().is_none_or(|b| point.as_os_str().len() >= b.point.as_os_str().len());
        if path.starts_with(&point) && longer {
            best = Some(Mount { source: f[0].to_owned(), point, fstype: f[2].to_owned() });
        }
    }
    best
}

/// The root of the subvolume, or file system, that holds `path`: its topmost ancestor on the same device.
fn subvolume(path: &Path) -> Result<PathBuf, String> {
    let at = path.canonicalize().map_err(|e| format!("{}: {}", path.display(), e.kind()))?;
    let dev = std::fs::metadata(&at).map_err(|e| format!("{}: {}", at.display(), e.kind()))?.dev();
    let same = |p: &Path| std::fs::metadata(p).is_ok_and(|m| m.dev() == dev);
    Ok(at.ancestors().take_while(|p| same(p)).last().unwrap_or(&at).to_path_buf())
}

/// Each configuration `snapper --jsonout list-configs` prints, by name, with the subvolume it covers.
pub fn configs(json: &str) -> Option<Vec<(String, String)>> {
    let doc: Value = serde_json::from_str(json).ok()?;
    let list = doc["configs"].as_array()?;
    list.iter().map(|c| Some((c["config"].as_str()?.to_owned(), c["subvolume"].as_str()?.to_owned()))).collect()
}

/// A btrfs file system's bytes from its folder in `/sys/fs/btrfs`: unallocated (its devices' size less what its
/// chunks take on them), free inside its data, and free inside its metadata.
pub fn space(fs: &Path) -> Result<[u64; 3], String> {
    let read = |p: PathBuf| -> Result<u64, String> {
        let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {}", p.display(), e.kind()))?;
        text.trim().parse().map_err(|_| format!("{}: not a count", p.display()))
    };
    let devices = std::fs::read_dir(fs.join("devices")).map_err(|e| format!("{}: {}", fs.display(), e.kind()))?;
    let mut size = 0u64;
    for d in devices.flatten() {
        size += read(d.path().join("size"))? * 512;
    }
    let alloc = |kind: &str, field: &str| read(fs.join("allocation").join(kind).join(field));
    let taken = ["data", "metadata", "system"]
        .iter()
        .try_fold(0u64, |sum, k| Ok::<_, String>(sum + alloc(k, "disk_total")?))?;
    let free = |kind| Ok::<_, String>(alloc(kind, "total_bytes")?.saturating_sub(alloc(kind, "bytes_used")?));
    Ok([size.saturating_sub(taken), free("data")?, free("metadata")?])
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
    use super::*;

    #[test]
    fn meminfo_and_mounts_read_as_the_kernel_writes_them() {
        let meminfo = "MemTotal:        7676544 kB\nMemFree:          300000 kB\nMemAvailable:    1042560 kB\n";
        assert_eq!(kilobytes(meminfo, "MemTotal"), Some(7676544));
        assert_eq!(kilobytes(meminfo, "MemAvailable"), Some(1042560));
        assert_eq!(kilobytes(meminfo, "Mem"), None);
        let mounts = "/dev/sda1 / btrfs rw 0 0\ntmpfs /tmp tmpfs rw 0 0\n/dev/sda1 /home btrfs rw 0 0\n\
                      /dev/sdb /home/a\\040b ext4 rw 0 0\ntmpfs /tmp tmpfs rw 0 0\n";
        let at = |p: &str| mount_of(mounts, Path::new(p)).map(|m| (m.point, m.fstype));
        assert_eq!(at("/tmp/x"), Some(("/tmp".into(), "tmpfs".into())));
        assert_eq!(at("/home/xel"), Some(("/home".into(), "btrfs".into())));
        assert_eq!(at("/home/a b/c"), Some(("/home/a b".into(), "ext4".into())));
        assert_eq!(at("/tmpx"), Some(("/".into(), "btrfs".into())));
        assert_eq!(at("/usr"), Some(("/".into(), "btrfs".into())));
    }

    #[test]
    fn snapper_configs_and_btrfs_space_read() {
        let json = r#"{"configs": [{"config": "root", "subvolume": "/"}, {"config": "home", "subvolume": "/home"}]}"#;
        assert_eq!(configs(json), Some(vec![("root".into(), "/".into()), ("home".into(), "/home".into())]));
        assert_eq!(configs("{}"), None);
        let fs = std::env::temp_dir().join(format!("fabrewk-btrfs-{}", std::process::id()));
        let put = |p: &str, v: &str| {
            let p = fs.join(p);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, v).unwrap();
        };
        put("devices/nvme0n1p6/size", "187516928\n");
        for (k, total, disk, used) in [
            ("data", "83642810368", "83642810368", "52387684352"),
            ("metadata", "3489660928", "6979321856", "1247035392"),
            ("system", "8388608", "16777216", "16384"),
        ] {
            put(&format!("allocation/{k}/total_bytes"), total);
            put(&format!("allocation/{k}/disk_total"), disk);
            put(&format!("allocation/{k}/bytes_used"), used);
        }
        // The figures `btrfs filesystem usage -b` gives for the same file system.
        assert_eq!(space(&fs), Ok([5369757696, 83642810368 - 52387684352, 3489660928 - 1247035392]));
        std::fs::remove_dir_all(&fs).unwrap();
        assert!(space(&fs).is_err());
    }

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
        let blind = Machine { at: m.at.clone(), values: vec![] };
        let all = limits(&blind, &eff);
        assert!(
            all.iter().any(|l| l.run == "suite" && l.name == "jobs" && l.value == Some(64) && l.source == "declared")
        );
    }
}
