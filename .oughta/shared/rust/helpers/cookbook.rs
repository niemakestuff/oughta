//! Helpers of the native tests from tests/cookbook.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use crate::common;
use std::path::{Path, PathBuf};

pub(crate) fn recipes() -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/cookbook");
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(root)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    assert!(!dirs.is_empty());
    dirs
}

/// Copies `from` into `to`, leaving out build output (`target/`) from local runs.
pub(crate) fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        let dest = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            if entry.file_name() != "target" {
                copy_dir(&path, &dest);
            }
        } else {
            std::fs::copy(&path, &dest).unwrap();
        }
    }
}

/// A fresh copy of the recipe `name`, in its own temporary directory.
pub(crate) fn fresh(name: &str) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let to = dir.path().join(name);
    copy_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/cookbook")
            .join(name),
        &to,
    );
    (dir, to)
}

/// `oughta run --format json ARGS` with `env` set: (exit code, name → (verdict, reason)).
pub(crate) fn read_rows(
    dir: &Path,
    args: &[&str],
    env: &[(&str, &str)],
    remove: &[&str],
) -> (i32, std::collections::BTreeMap<String, (String, String)>) {
    let mut cmd = common::oughta(dir);
    cmd.args(["run", "--format", "json"]).args(args);
    for (k, v) in env {
        cmd.env(k, v);
    }
    for k in remove {
        cmd.env_remove(k);
    }
    let out = cmd.output().unwrap();
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
        panic!(
            "{e}: {}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
    });
    let mut rows = std::collections::BTreeMap::new();
    for row in v["oughts"].as_array().unwrap() {
        let text = |key: &str| row[key].as_str().unwrap_or("").to_string();
        rows.insert(text("name"), (text("verdict"), text("reason")));
    }
    (out.status.code().unwrap(), rows)
}

/// The (verdict, reason) of `name` read by `oughta run NAME --skip-cue`, with `env` set.
pub(crate) fn verdict(dir: &Path, name: &str, env: &[(&str, &str)]) -> (String, String) {
    let (_, rows) = read_rows(dir, &[name, "--skip-cue"], env, &[]);
    rows[name].clone()
}

pub(crate) fn git(dir: &Path, args: &[&str]) {
    let out = std::process::Command::new("git")
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.com",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.autocrlf=false",
        ])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// An HTTP server on 127.0.0.1 answering every request for a path in `routes` with its
/// (status line, extra header lines, body), and 404 otherwise. Returns its base URL.
pub(crate) fn http_server(
    routes: Vec<(&'static str, &'static str, &'static str, &'static str)>,
) -> String {
    use std::io::{BufRead, BufReader, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut first = String::new();
            if reader.read_line(&mut first).is_err() {
                continue;
            }
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
                    break;
                }
            }
            let mut words = first.split_whitespace();
            let method = words.next().unwrap_or("");
            let path = words.next().unwrap_or("");
            let (status, headers, body) = routes
                .iter()
                .find(|r| r.0 == path)
                .map(|r| (r.1, r.2, r.3))
                .unwrap_or(("404 Not Found", "", "not found"));
            let mut answer = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n{headers}\r\n",
                body.len()
            );
            if method != "HEAD" {
                answer.push_str(body);
            }
            let _ = stream.write_all(answer.as_bytes());
        }
    });
    base
}

/// A local URL nothing listens on.
pub(crate) fn closed_url() -> String {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    format!("http://{}", listener.local_addr().unwrap())
}

/// A stand-in for a model's command line, as a Rust program: it saves its arguments to
/// `arguments.txt` next to itself, one per block, prints `answer.txt` and `error.txt` and exits
/// with the code in `exit_code.txt`.
pub(crate) const FAKE_JUDGE: &str = r#"
fn main() {
    let dir = std::env::current_exe().unwrap().parent().unwrap().to_path_buf();
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    std::fs::write(dir.join("arguments.txt"), arguments.join("\n<end of argument>\n")).unwrap();
    let mut input = Vec::new();
    std::io::Read::read_to_end(&mut std::io::stdin(), &mut input).unwrap();
    std::fs::write(dir.join("input.txt"), input).unwrap();
    let read = |name: &str| std::fs::read_to_string(dir.join(name)).unwrap_or_default();
    print!("{}", read("answer.txt"));
    eprint!("{}", read("error.txt"));
    std::process::exit(read("exit_code.txt").trim().parse().unwrap_or(0));
}
"#;

/// Builds `FAKE_JUDGE` in `dir` with rustc, as the program `judge`. Returns its path.
pub(crate) fn fake_judge(dir: &Path) -> PathBuf {
    fake_program(dir, "judge")
}

/// Builds `FAKE_JUDGE` in `dir` as the program `name`, a stand-in for any command line that
/// prints a set answer. Returns its path.
pub(crate) fn fake_program(dir: &Path, name: &str) -> PathBuf {
    let source = dir.join(format!("{name}.rs"));
    std::fs::write(&source, FAKE_JUDGE).unwrap();
    let exe = dir.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let out = std::process::Command::new(rustc)
        .args(["--edition", "2021", "-o"])
        .arg(&exe)
        .arg(&source)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    exe
}
