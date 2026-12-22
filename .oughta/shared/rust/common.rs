#![allow(dead_code)]

use std::path::{Path, PathBuf};

use assert_cmd::Command;
use serde_json::Value;

/// The `oughta` binary under test, through a hard link of our own. Every `cargo test` in the same
/// target directory re-links `target/debug/oughta`, even when nothing changed, and the path is
/// missing for that moment: under `oughta run`, many cargo tests run at once.
pub fn bin() -> PathBuf {
    static BIN: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    BIN.get_or_init(|| {
        let built = PathBuf::from(env!("CARGO_BIN_EXE_oughta"));
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("bin");
        let _ = std::fs::create_dir_all(&dir);
        for _ in 0..500 {
            if let Some(linked) = link_binary(&built, &dir) {
                return linked;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        built
    })
    .clone()
}

/// A hard link to `built` in `dir`, named after its size and time, so every test process of
/// one build shares it; links to earlier builds are removed where possible.
fn link_binary(built: &Path, dir: &Path) -> Option<PathBuf> {
    let meta = std::fs::metadata(built).ok()?;
    let time = meta
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?;
    let name = format!("oughta-{}-{}", meta.len(), time.as_nanos());
    let linked = dir.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    if !linked.exists() {
        let partial = dir.join(format!("partial-{}", std::process::id()));
        let _ = std::fs::remove_file(&partial);
        std::fs::hard_link(built, &partial).ok()?;
        if std::fs::rename(&partial, &linked).is_err() {
            let _ = std::fs::remove_file(&partial);
        }
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let file = entry.file_name().to_string_lossy().into_owned();
            if file.starts_with("oughta-") && !file.starts_with(&name) {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }
    linked.exists().then_some(linked)
}

/// `oughta` run in `dir`, with a clean environment for the parts that matter.
pub fn oughta(dir: &Path) -> Command {
    let mut cmd = Command::new(bin());
    cmd.current_dir(dir)
        .env_remove("OUGHTA_IS_RUNNING")
        .env("NO_COLOR", "1");
    cmd
}

/// A temporary directory holding a fresh project made by `oughta init`.
pub fn project() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    oughta(dir.path())
        .args(["init", "--agents-md", "no", "--ci-setup", "none"])
        .assert()
        .success();
    dir
}

/// Writes `text` to `root/rel`, creating parent directories.
pub fn write(root: &Path, rel: &str, text: &str) -> PathBuf {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, text).unwrap();
    path
}

pub fn read(root: &Path, rel: &str) -> String {
    std::fs::read_to_string(root.join(rel)).unwrap()
}

/// A valid rig whose probe always passes (for `checked: always`).
pub const PASSING_RIG: &str = "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n";

/// `oughta status --format json`, as name → entry.
pub fn status_json(dir: &Path) -> serde_json::Map<String, serde_json::Value> {
    let out = oughta(dir)
        .args(["status", "--format", "json"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let mut map = serde_json::Map::new();
    for e in v["oughts"].as_array().unwrap() {
        map.insert(e["name"].as_str().unwrap().to_string(), e.clone());
    }
    map.insert("<orphans>".into(), v["orphans"].clone());
    map
}

pub fn drift_of(dir: &Path, name: &str) -> String {
    status_json(dir)[name]["drift"]
        .as_str()
        .unwrap()
        .to_string()
}

/// `oughta lock ARGS`, returning (exit code, stdout).
pub fn lock(dir: &Path, args: &[&str]) -> (i32, String) {
    let out = oughta(dir).arg("lock").args(args).output().unwrap();
    let text =
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    (out.status.code().unwrap(), text)
}

/// Fails with every phrase of `needed` that `text` lacks.
pub fn assert_has(name: &str, text: &str, needed: &[&str]) {
    let missing: Vec<&&str> = needed.iter().filter(|n| !text.contains(**n)).collect();
    assert!(missing.is_empty(), "{name} lacks {missing:?}");
}

/// A repository file, with LF line endings.
pub fn file(rel: &str) -> String {
    std::fs::read_to_string(root().join(rel))
        .unwrap_or_else(|e| panic!("{rel}: {e}"))
        .replace("\r\n", "\n")
}

/// `oughta ARGS` in human form: exit code and stdout + stderr.
pub fn human(p: &Path, args: &[&str]) -> (i32, String) {
    let out = oughta(p).args(args).output().unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr),
    )
}

/// `oughta ARGS --format json`: exit code and the document.
pub fn json(p: &Path, args: &[&str]) -> (i32, Value) {
    let out = oughta(p)
        .args(args)
        .args(["--format", "json"])
        .output()
        .unwrap();
    let v = serde_json::from_slice(&out.stdout).unwrap_or_else(|_| {
        panic!(
            "no json: {}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
    });
    (out.status.code().unwrap(), v)
}

/// Every `.md` file under `dir`.
pub fn markdown_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            markdown_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "md") {
            out.push(path);
        }
    }
}

/// The names of the rows of a `run` or `drill` document, in order.
pub fn names(v: &Value) -> Vec<String> {
    v["oughts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["name"].as_str().unwrap().to_string())
        .collect()
}

/// `oughta ARGS` in `dir`: (exit code, stdout, stderr).
pub fn output(dir: &Path, args: &[&str]) -> (i32, String, String) {
    let out = oughta(dir).args(args).output().unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// The repository root.
pub fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// Every `.rs` file under `dir`.
pub fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// `unlocked`, then locked.
pub fn setup(checked: &str, rig: &str) -> tempfile::TempDir {
    let dir = unlocked(checked, rig);
    let (code, out) = lock(dir.path(), &["x"]);
    assert_eq!(code, 0, "{out}");
    dir
}

/// A command that sleeps for `secs` seconds, as a Starlark list.
pub fn sleep_cmd(secs: u32) -> String {
    if cfg!(windows) {
        // ping, not PowerShell, which can take seconds to start on a busy machine: N echoes take
        // N - 1 seconds.
        format!("[\"ping\", \"-n\", \"{}\", \"127.0.0.1\"]", secs + 1)
    } else {
        format!("[\"sleep\", \"{secs}\"]")
    }
}

/// `oughta status` as text: where a BROKEN ought's error shows.
pub fn status_text(p: &Path) -> String {
    let out = oughta(p).arg("status").output().unwrap();
    String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr)
}

/// A project with one ought `x` (`checked` as given) whose rig is `rig`, not locked.
pub fn unlocked(checked: &str, rig: &str) -> tempfile::TempDir {
    let dir = project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        &format!("intent: t\nx:\n  intent: X.\n  checked: {checked}\n"),
    );
    write(p, ".oughta/rigs/x/rig.star", rig);
    dir
}

/// A project with `spec` as `oughts/top.yaml` and passing rigs for its oughts `one` and `two`,
/// locked.
pub fn locked_one_and_two(spec: &str) -> tempfile::TempDir {
    let dir = project();
    let p = dir.path();
    write(p, "oughts/top.yaml", spec);
    write(p, ".oughta/rigs/one/rig.star", PASSING_RIG);
    write(p, ".oughta/rigs/two/rig.star", PASSING_RIG);
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    dir
}

/// Windows: gives this test process a console if it has none (started detached, as from a
/// service), so `GenerateConsoleCtrlEvent` reaches a child started after this call. The standard
/// handles stay where they were.
#[cfg(windows)]
pub fn ensure_console() {
    use windows_sys::Win32::System::Console::{
        AllocConsole, GetStdHandle, STD_ERROR_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE,
        SetStdHandle,
    };
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let kinds = [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE];
        // SAFETY: plain Win32 calls on this process's own handles.
        unsafe {
            let handles = kinds.map(|kind| GetStdHandle(kind));
            if AllocConsole() != 0 {
                for (kind, handle) in kinds.into_iter().zip(handles) {
                    SetStdHandle(kind, handle);
                }
            }
        }
    });
}

/// One entry of a wheel: its path, its Unix mode (what pip reads) and its bytes.
pub struct WheelEntry {
    pub name: String,
    pub mode: u32,
    pub data: Vec<u8>,
}

/// Builds `oughta-1.2.3-py3-none-linux_x86_64.whl` with release.yml's own wheel script, run as the
/// build job runs it: in a copy of the repository files it reads, with a stand-in binary `exe`.
/// Returns the wheel's entries, in order.
pub fn release_wheel(exe: &str) -> Vec<WheelEntry> {
    let release = file(".github/workflows/release.yml");
    let start = release.find("<<'PY'\n").expect("the wheel script") + "<<'PY'\n".len();
    let end = start + release[start..].find("\n          PY\n").expect("its end");
    let script: String = release[start..end]
        .lines()
        .map(|l| l.strip_prefix("          ").unwrap_or(l))
        .collect::<Vec<_>>()
        .join("\n");
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    std::fs::create_dir(p.join("out")).unwrap();
    for name in ["README.md", "LICENSE-MIT", "LICENSE-APACHE"] {
        std::fs::copy(root().join(name), p.join(name)).unwrap();
    }
    // Generated by the release workflow before it builds wheels.
    std::fs::write(p.join("THIRD-PARTY-LICENSES.txt"), "Third-party licenses\n").unwrap();
    std::fs::write(p.join("build.py"), script).unwrap();
    std::fs::write(p.join(exe), b"binary").unwrap();
    // Each entry as a line: mode, name, hex bytes.
    let dump = "import sys, zipfile\n\
        z = zipfile.ZipFile(sys.argv[1])\n\
        for i in z.infolist():\n    \
            print(i.external_attr >> 16, i.filename, z.read(i).hex())\n";
    std::fs::write(p.join("dump.py"), dump).unwrap();
    let python = ["python3", "python"]
        .into_iter()
        .find(|py| {
            std::process::Command::new(py)
                .arg("--version")
                .output()
                .is_ok_and(|o| o.status.success())
        })
        .expect("Python, to run the wheel script");
    let built = std::process::Command::new(python)
        .current_dir(p)
        .args(["-I", "build.py", exe, "1.2.3", "linux_x86_64", exe])
        .output()
        .unwrap();
    assert!(built.status.success(), "{built:?}");
    let dumped = std::process::Command::new(python)
        .current_dir(p)
        .args([
            "-I",
            "dump.py",
            "out/oughta-1.2.3-py3-none-linux_x86_64.whl",
        ])
        .output()
        .unwrap();
    assert!(dumped.status.success(), "{dumped:?}");
    String::from_utf8(dumped.stdout)
        .unwrap()
        .lines()
        .map(|line| {
            let mut fields = line.trim_end().split(' ');
            let mode = fields.next().unwrap().parse().unwrap();
            let name = fields.next().unwrap().to_string();
            let hex = fields.next().unwrap_or("");
            let data = (0..hex.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
                .collect();
            WheelEntry { name, mode, data }
        })
        .collect()
}

/// The entry named `name`, as text.
pub fn wheel_text(entries: &[WheelEntry], name: &str) -> String {
    let entry = entries
        .iter()
        .find(|e| e.name == name)
        .unwrap_or_else(|| panic!("the wheel has no {name}"));
    String::from_utf8(entry.data.clone()).unwrap()
}

/// The wheel's RECORD lists every other entry once, with its sha256 (URL-safe base64, unpadded)
/// and size, as pip checks it, and lists itself last without either.
pub fn assert_wheel_record(entries: &[WheelEntry]) {
    use sha2::{Digest, Sha256};
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let record_name = entries
        .iter()
        .map(|e| e.name.as_str())
        .find(|n| n.ends_with(".dist-info/RECORD"))
        .expect("a RECORD");
    let record = wheel_text(entries, record_name);
    let mut expected: Vec<String> = entries
        .iter()
        .filter(|e| e.name != record_name)
        .map(|e| {
            let digest = Sha256::digest(&e.data);
            let mut encoded = String::new();
            for chunk in digest.chunks(3) {
                let n = chunk.iter().fold(0u32, |n, b| n << 8 | u32::from(*b))
                    << (8 * (3 - chunk.len()));
                for i in 0..=chunk.len() {
                    encoded.push(ALPHABET[(n >> (18 - 6 * i) & 63) as usize] as char);
                }
            }
            format!("{},sha256={encoded},{}", e.name, e.data.len())
        })
        .collect();
    expected.push(format!("{record_name},,"));
    let listed: Vec<&str> = record.lines().collect();
    assert_eq!(listed, expected, "RECORD");
}

/// The outcome of a drilled row of `oughta drill --format json`, as human output shows it:
/// `DRILL PASS` with no mismatches, `DRILL FAIL` with some, `ERROR` with a reason instead. `None`
/// for a row that wasn't drilled.
pub fn drill_outcome(row: &Value) -> Option<&'static str> {
    if row["result"] != "drilled" {
        return None;
    }
    match (row["mismatches"].as_array(), row.get("reason")) {
        (Some(m), None) if m.is_empty() => Some("DRILL PASS"),
        (Some(_), None) => Some("DRILL FAIL"),
        (None, Some(_)) => Some("ERROR"),
        _ => None,
    }
}
