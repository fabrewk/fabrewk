//! Linux's readers of the machine (formula 1h point 3): the memory from `/proc/meminfo`, the mounts from
//! `/proc/self/mounts`, the snapshot configurations from `snapper`, and btrfs's space from `/sys/fs/btrfs`. Each
//! parser takes the text as the kernel or the tool writes it, so that it is tested apart from the machine it runs on.

use super::{Detected, Machine};
use serde_json::{Value, json};
use std::ffi::OsStr;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const MB: u64 = 1024 * 1024;
pub const MEMORY: &str = "/proc/meminfo";
pub const CORES: &str = "sched_getaffinity";

/// The total and the available memory, in megabytes.
pub fn memory() -> [Result<u64, String>; 2] {
    let meminfo = std::fs::read_to_string(MEMORY).map_err(|e| format!("{MEMORY}: {}", e.kind()));
    let field =
        |f: &str| meminfo.clone().and_then(|t| kilobytes(&t, f).map(|kb| kb / 1024).ok_or(format!("no {f} in it")));
    [field("MemTotal"), field("MemAvailable")]
}

/// What Linux keeps of the repository's and the temporary folder's mounts: the repository's file system, whether the
/// temporary folder is held in memory, the snapshot configuration that covers the repository (`snapper` looked for in
/// `path`), and btrfs's space when the repository is on btrfs, its file system's `size` given. Why a value is none names
/// no path of the machine (F1H-3).
pub fn read(m: &mut Machine, root: &Path, tmp: &Path, path: Option<&OsStr>, size: Result<u64, String>) {
    // Read as bytes: a mount's point need not be UTF-8 (F1H-36).
    let mounts = std::fs::read("/proc/self/mounts").map_err(|e| format!("/proc/self/mounts: {}", e.kind()));
    let of = |p: &Path, what: &str| -> Result<Mount, String> {
        let at = p.canonicalize().map_err(|e| format!("{what}: {}", e.kind()))?;
        mount_of(mounts.as_deref().map_err(Clone::clone)?, &at).ok_or_else(|| format!("no mount holds {what}"))
    };
    let repository = of(root, "the repository");
    let fstype = repository.clone().map(|m| json!(m.fstype));
    m.values.push(Detected { name: "disk.repositoryFileSystem", value: fstype, how: "/proc/self/mounts" });
    let memory = of(tmp, "the temporary folder").map(|m| json!(matches!(m.fstype.as_str(), "tmpfs" | "ramfs")));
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
        Ok(covering(configs, &sub, identity))
    });
    m.values.push(Detected { name: "snapshots.repository", value: covered, how: "snapper --jsonout list-configs" });
    m.values.extend(figures(&repository, Path::new("/sys/fs/btrfs"), size));
}

/// A folder's device and inode, which name a subvolume however it is mounted.
fn identity(p: &Path) -> Option<(u64, u64)> {
    std::fs::metadata(p).ok().map(|m| (m.dev(), m.ino()))
}

/// The configuration, by name, whose subvolume is `sub`, or `false` when none covers it: the same folder by its
/// `identity`, as a bind mount shows a subvolume at another path (F1H-1).
pub fn covering(configs: Vec<(String, String)>, sub: &Path, identity: impl Fn(&Path) -> Option<(u64, u64)>) -> Value {
    let at = identity(sub);
    let found = configs.into_iter().find(|(_, s)| at.is_some() && identity(Path::new(s)) == at);
    found.map_or(json!(false), |(name, _)| json!(name))
}

/// btrfs's figures for the repository's mount, read under `sys` (`/sys/fs/btrfs`): none at all when its file system is
/// another one, or when the mount could not be read, since then they say nothing of it.
pub fn figures(repository: &Result<Mount, String>, sys: &Path, size: Result<u64, String>) -> Vec<Detected> {
    let Some(mount) = repository.as_ref().ok().filter(|m| m.fstype == "btrfs") else { return vec![] };
    let space = btrfs(mount, sys, size);
    let names = ["btrfs.unallocatedMegabytes", "btrfs.dataFreeMegabytes", "btrfs.metadataFreeMegabytes"];
    let at = |i: usize| space.clone().and_then(|s| s[i].clone()).map(|v| json!(v));
    // The unallocated space is read from the file system's size too (F1H-15).
    let how = ["/sys/fs/btrfs and df -Pk", "/sys/fs/btrfs", "/sys/fs/btrfs"];
    names.into_iter().enumerate().map(|(i, name)| Detected { name, value: at(i), how: how[i] }).collect()
}

/// The space of the btrfs file system on `mount`, from its folder under `sys` (`/sys/fs/btrfs`): the one that lists
/// the mount's device.
pub fn btrfs(mount: &Mount, sys: &Path, size: Result<u64, String>) -> Result<[Result<u64, String>; 3], String> {
    let device = mount.source.canonicalize().map_err(|e| format!("its device: {}", e.kind()))?;
    let name = device.file_name().and_then(OsStr::to_str).ok_or("its device has no name")?.to_owned();
    let fs = std::fs::read_dir(sys).map_err(|e| format!("{}: {}", sys.display(), e.kind()))?;
    let fs = fs.flatten().map(|e| e.path()).find(|p| p.join("devices").join(&name).exists());
    space(&fs.ok_or_else(|| format!("no file system of {} holds its device", sys.display()))?, size)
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
    pub source: PathBuf,
    pub point: PathBuf,
    pub fstype: String,
}

/// The mount that holds `path` (canonical): the last listed whose point is its longest prefix, as the kernel stacks
/// them. The points' and devices' escapes (`\040` for a space) are undone; their bytes need not be UTF-8.
pub fn mount_of(mounts: &[u8], path: &Path) -> Option<Mount> {
    let unescape = |b: &[u8]| {
        let mut out = Vec::new();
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
    for line in mounts.split(|b| *b == b'\n') {
        let f: Vec<&[u8]> = line.split(|b| *b == b' ').collect();
        if f.len() < 3 {
            continue;
        }
        let point = unescape(f[1]);
        let longer = best.as_ref().is_none_or(|b| point.as_os_str().len() >= b.point.as_os_str().len());
        if path.starts_with(&point) && longer {
            best = Some(Mount { source: unescape(f[0]), point, fstype: String::from_utf8_lossy(f[2]).into_owned() });
        }
    }
    best
}

/// The root of the subvolume, or file system, that holds `path`: its topmost ancestor on the same device.
pub fn subvolume(path: &Path) -> Result<PathBuf, String> {
    let at = path.canonicalize().map_err(|e| format!("the repository: {}", e.kind()))?;
    let dev = std::fs::metadata(&at).map_err(|e| format!("the repository: {}", e.kind()))?.dev();
    let same = |p: &Path| std::fs::metadata(p).is_ok_and(|m| m.dev() == dev);
    Ok(at.ancestors().take_while(|p| same(p)).last().unwrap_or(&at).to_path_buf())
}

/// Each configuration `snapper --jsonout list-configs` prints, by name, with the subvolume it covers.
pub fn configs(json: &str) -> Option<Vec<(String, String)>> {
    let doc: Value = serde_json::from_str(json).ok()?;
    let list = doc["configs"].as_array()?;
    list.iter().map(|c| Some((c["config"].as_str()?.to_owned(), c["subvolume"].as_str()?.to_owned()))).collect()
}

/// How many copies of its data each btrfs profile keeps, as `statfs` divides the file system's size by them.
const COPIES: [(&str, u64); 9] = [
    ("single", 1),
    ("dup", 2),
    ("raid0", 1),
    ("raid1", 2),
    ("raid10", 2),
    ("raid5", 1),
    ("raid6", 1),
    ("raid1c3", 3),
    ("raid1c4", 4),
];

/// A btrfs file system's megabytes from its folder in `/sys/fs/btrfs`: unallocated (its own size, which is `size`, as
/// `statfs` gives it, times the copies its data's profile keeps, less what its chunks take: never its devices' size,
/// which a resized file system does not fill, F1H-2), free inside its data, and free inside its metadata.
pub fn space(fs: &Path, size: Result<u64, String>) -> Result<[Result<u64, String>; 3], String> {
    // Each counter named under its file system's folder, which names no more of the machine (F1H-3).
    let read = |p: &str| -> Result<u64, String> {
        let text = std::fs::read_to_string(fs.join(p)).map_err(|e| format!("{p}: {}", e.kind()))?;
        text.trim().parse().map_err(|_| format!("{p}: not a count"))
    };
    let alloc = |kind: &str, field: &str| read(&format!("allocation/{kind}/{field}"));
    // A profile that cannot be listed leaves the unallocated space none, saying so, and the free space as read
    // (F1H-16, F1H-19).
    let profiles = std::fs::read_dir(fs.join("allocation/data"))
        .map(|d| d.flatten().map(|e| e.file_name()).collect::<Vec<_>>())
        .map_err(|e| format!("allocation/data: {}", e.kind()));
    let copies = profiles.map(|p| p.iter().filter_map(|f| COPIES.iter().find(|(c, _)| f == c).map(|c| c.1)).collect());
    let taken =
        ["data", "metadata", "system"].iter().try_fold(0u64, |sum, k| Ok::<_, String>(sum + alloc(k, "disk_total")?));
    let unallocated = copies.and_then(|copies: Vec<u64>| match copies[..] {
        [n] => size.and_then(|s| Ok(s.saturating_mul(n).saturating_sub(taken?))),
        _ => Err("its data is kept in more than one profile, or in none".to_owned()),
    });
    let free = |kind| Ok::<_, String>(alloc(kind, "total_bytes")?.saturating_sub(alloc(kind, "bytes_used")?) / MB);
    Ok([unallocated.map(|b| b / MB), free("data"), free("metadata")])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn meminfo_and_mounts_read_as_the_kernel_writes_them() {
        let meminfo = "MemTotal:        7676544 kB\nMemFree:          300000 kB\nMemAvailable:    1042560 kB\n";
        assert_eq!(kilobytes(meminfo, "MemTotal"), Some(7676544));
        assert_eq!(kilobytes(meminfo, "MemAvailable"), Some(1042560));
        assert_eq!(kilobytes(meminfo, "Mem"), None);
        let mounts = "/dev/sda1 / btrfs rw 0 0\ntmpfs /tmp tmpfs rw 0 0\n/dev/sda1 /home btrfs rw 0 0\n\
                      /dev/disk/by-label/My\\040Disk /home/a\\040b ext4 rw 0 0\ntmpfs /tmp tmpfs rw 0 0\n";
        let at = |p: &str| mount_of(mounts.as_bytes(), Path::new(p)).map(|m| (m.point, m.fstype));
        // A device's path is unescaped as its point is (F1H-25).
        let device = |p: &str| mount_of(mounts.as_bytes(), Path::new(p)).map(|m| m.source);
        assert_eq!(device("/home/a b/c"), Some("/dev/disk/by-label/My Disk".into()));
        assert_eq!(at("/tmp/x"), Some(("/tmp".into(), "tmpfs".into())));
        assert_eq!(at("/home/xel"), Some(("/home".into(), "btrfs".into())));
        assert_eq!(at("/home/a b/c"), Some(("/home/a b".into(), "ext4".into())));
        assert_eq!(at("/tmpx"), Some(("/".into(), "btrfs".into())));
        assert_eq!(at("/usr"), Some(("/".into(), "btrfs".into())));
        // A line with fewer than three fields is skipped; one with three is read; digits are an escape only after `\`.
        let mounts = "tmpfs /x tmpfs\nbroken /y\n/dev/sdc /data/v123x ext4 rw 0 0\n";
        let mounts = mounts.as_bytes();
        assert_eq!(mount_of(mounts, Path::new("/x/a")).map(|m| m.fstype), Some("tmpfs".into()));
        assert_eq!(mount_of(mounts, Path::new("/y/a")), None);
        assert_eq!(mount_of(mounts, Path::new("/data/v123x/a")).map(|m| m.point), Some("/data/v123x".into()));
        // A mount whose point is no UTF-8 hides none of the others, and is found by its own bytes (F1H-36).
        let mounts = b"/dev/sda1 / ext4 rw 0 0\ntmpfs /tmp tmpfs rw 0 0\n/dev/sdb /mnt/\xff ext4 rw 0 0\n";
        assert_eq!(mount_of(mounts, Path::new("/tmp/x")).map(|m| m.fstype), Some("tmpfs".into()));
        let odd =
            PathBuf::from(<std::ffi::OsString as std::os::unix::ffi::OsStringExt>::from_vec(b"/mnt/\xff/r".to_vec()));
        assert_eq!(mount_of(mounts, &odd).map(|m| m.source), Some("/dev/sdb".into()));
    }

    #[test]
    fn a_subvolume_is_the_topmost_ancestor_on_its_device_and_a_configuration_covers_it_by_its_path() {
        let dir = std::env::temp_dir().join(format!("fabrewk-sub-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("a/b")).unwrap();
        let dev = |p: &Path| std::fs::metadata(p).unwrap().dev();
        let sub = subvolume(&dir.join("a/b")).unwrap();
        assert!(dir.canonicalize().unwrap().starts_with(&sub), "{}", sub.display());
        assert_eq!(dev(&sub), dev(&dir));
        assert!(sub.parent().is_none_or(|p| dev(p) != dev(&sub)), "{}", sub.display());
        assert!(subvolume(&dir.join("none")).is_err());
        let a = dir.join("a").canonicalize().unwrap();
        let configs = vec![("root".to_owned(), "/".to_owned()), ("a".to_owned(), a.display().to_string())];
        assert_eq!(covering(configs.clone(), &a, identity), json!("a"));
        assert_eq!(covering(configs, &dir.join("a/b").canonicalize().unwrap(), identity), json!(false));
        // A subvolume bound at another path is the one its configuration names (F1H-1); one that cannot be looked at
        // is covered by none.
        let id = |p: &Path| match p.to_str()? {
            "/srv/data" | "/mnt/data" => Some((40, 256)),
            "/" => Some((30, 256)),
            _ => None,
        };
        let configs = vec![("root".to_owned(), "/".to_owned()), ("data".to_owned(), "/srv/data".to_owned())];
        assert_eq!(covering(configs.clone(), Path::new("/mnt/data"), id), json!("data"));
        assert_eq!(covering(configs, Path::new("/gone"), id), json!(false));
        assert_eq!(covering(vec![("x".into(), "/gone".into())], Path::new("/also-gone"), id), json!(false));
        std::fs::remove_dir_all(&dir).unwrap();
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
        std::fs::create_dir_all(fs.join("allocation/data/single")).unwrap();
        for (k, total, disk, used) in [
            ("data", "83642810368", "83642810368", "52387684352"),
            ("metadata", "3489660928", "6979321856", "1247035392"),
            ("system", "8388608", "16777216", "16384"),
        ] {
            put(&format!("allocation/{k}/total_bytes"), total);
            put(&format!("allocation/{k}/disk_total"), disk);
            put(&format!("allocation/{k}/bytes_used"), used);
        }
        // The figures `btrfs filesystem usage -b` gives for the same file system, in megabytes, its size as statfs
        // gives it.
        let size = Ok(187516928 * 512);
        let all = |r: Result<[Result<u64, String>; 3], String>| r.map(|s| s.map(|v| v.unwrap()));
        assert_eq!(all(space(&fs, size.clone())), Ok([5121, 29807, 2138]));
        // A file system resized below its device is read by its own size, never its device's (F1H-2); its data kept
        // twice doubles what statfs gives; data in two profiles, or a size unknown, leaves it none, saying why.
        assert_eq!(space(&fs, Ok(93_000_000_000)).unwrap()[0], Ok(2251));
        std::fs::rename(fs.join("allocation/data/single"), fs.join("allocation/data/dup")).unwrap();
        assert_eq!(space(&fs, Ok(46_500_000_000)).unwrap()[0], Ok(2251));
        std::fs::create_dir_all(fs.join("allocation/data/raid1")).unwrap();
        assert!(space(&fs, size.clone()).unwrap()[0].as_ref().is_err_and(|e| e.contains("more than one profile")));
        std::fs::remove_dir(fs.join("allocation/data/raid1")).unwrap();
        assert_eq!(space(&fs, Err("df failed".into())).unwrap(), [Err("df failed".into()), Ok(29807), Ok(2138)]);
        std::fs::rename(fs.join("allocation/data/dup"), fs.join("allocation/data/single")).unwrap();
        // A profile folder that cannot be listed leaves only the unallocated space none (F1H-16); a counter that cannot
        // be read is named by its place in the file system's folder only (F1H-3).
        let mode =
            |m| std::fs::set_permissions(fs.join("allocation/data"), std::fs::Permissions::from_mode(m)).unwrap();
        mode(0o311);
        let read = space(&fs, size.clone()).unwrap();
        mode(0o755);
        assert!(read[0] == Err("allocation/data: permission denied".into()) && read[1] == Ok(29807), "{read:?}");
        assert_eq!(read[2], Ok(2138));
        std::fs::remove_file(fs.join("allocation/metadata/bytes_used")).unwrap();
        let read = space(&fs, size.clone()).unwrap();
        assert_eq!(read[2], Err("allocation/metadata/bytes_used: entity not found".into()));
        put("allocation/metadata/bytes_used", "1247035392");
        // The file system whose folder lists the mount's device; none for another file system or device.
        let device = fs.join("nvme0n1p6");
        std::fs::write(&device, "").unwrap();
        let sys = std::env::temp_dir().join(format!("fabrewk-sys-{}", std::process::id()));
        std::fs::create_dir_all(&sys).unwrap();
        std::os::unix::fs::symlink(&fs, sys.join("d981e36c")).unwrap();
        let mount = |fstype: &str, source: &Path| Mount {
            source: source.to_path_buf(),
            point: "/".into(),
            fstype: fstype.into(),
        };
        assert_eq!(all(btrfs(&mount("btrfs", &device), &sys, size.clone())), Ok([5121, 29807, 2138]));
        // btrfs's figures for a repository on btrfs; none for one on another file system, or whose mount is unknown.
        let shown = |r: Result<Mount, String>| -> Vec<(&str, Result<Value, String>)> {
            figures(&r, &sys, size.clone()).into_iter().map(|d| (d.name, d.value)).collect()
        };
        assert_eq!(
            shown(Ok(mount("btrfs", &device))),
            [
                ("btrfs.unallocatedMegabytes", Ok(json!(5121))),
                ("btrfs.dataFreeMegabytes", Ok(json!(29807))),
                ("btrfs.metadataFreeMegabytes", Ok(json!(2138)))
            ]
        );
        // The unallocated space names both its sources (F1H-15).
        let how: Vec<&str> = figures(&Ok(mount("btrfs", &device)), &sys, size.clone()).iter().map(|d| d.how).collect();
        assert_eq!(how, ["/sys/fs/btrfs and df -Pk", "/sys/fs/btrfs", "/sys/fs/btrfs"]);
        assert!(shown(Ok(mount("ext4", &device))).is_empty() && shown(Err("no mount".into())).is_empty());
        let unread = shown(Ok(mount("btrfs", &fs.join("none"))));
        assert!(unread.len() == 3 && unread.iter().all(|(_, v)| v.is_err()), "{unread:?}");
        std::fs::write(fs.join("sda1"), "").unwrap();
        assert!(btrfs(&mount("btrfs", &fs.join("sda1")), &sys, size).is_err_and(|e| e.contains("holds its device")));
        std::fs::remove_dir_all(&sys).unwrap();
        std::fs::remove_dir_all(&fs).unwrap();
        assert!(space(&fs, Ok(1)).unwrap().iter().all(Result::is_err));
    }
}
