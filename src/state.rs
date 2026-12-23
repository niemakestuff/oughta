//! Per-ought state in `.oughta/rigs/<name>/state/`: `last.json`, `last.output`,
//! `history.jsonl`, `store.json` and the ought guard `.guard`.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::drift::{Assessment, Workspace};
use crate::error::{Error, Result};
use crate::fsutil::write_atomic;
use crate::lock::LockEntry;
use crate::project::Project;
use crate::rig::context::{PreviousData, TimeData};
use crate::verdict::VerdictKind;

/// The last reading of an ought, as far as verdicts go.
#[derive(Debug, Clone)]
pub struct Last {
    pub kind: VerdictKind,
    pub reason: String,
    pub read_at: jiff::Timestamp,
    pub last_passed_at: Option<jiff::Timestamp>,
    /// The tests outside the boundary its probe ran.
    pub outside_tests: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LastJson {
    pub verdict: String,
    pub reason: String,
    pub read_at: String,
    #[serde(deserialize_with = "present")]
    pub last_passed_at: Option<String>,
    #[serde(deserialize_with = "present")]
    pub last_cue_ms: Option<u64>,
    /// `history.jsonl`'s length with this reading's line, so the next line can tell a cut
    /// line without reading the file.
    pub history_length: u64,
    pub intent_hash: String,
    pub checked_hash: String,
    pub rig_hash: String,
    /// The tests outside the boundary the probe ran; left out when it ran none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outside_tests: Vec<String>,
}

/// A nullable field that must still be there: serde would read a missing `Option` as `None`,
/// and a `last.json` missing a field oughta writes is damaged.
fn present<'de, D, T>(d: D) -> std::result::Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::deserialize(d)
}

/// One line of `history.jsonl`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryLine {
    pub verdict: String,
    pub reason: String,
    pub cue_ms: Option<u64>,
    pub probe_ms: Option<u64>,
    pub read_at: String,
    pub intent_hash: String,
    pub checked_hash: String,
    pub rig_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoreJson {
    intent_hash: String,
    checked_hash: String,
    rig_hash: String,
    stored_value: serde_json::Value,
}

fn same_hashes(a: (&str, &str, &str), h: &LockEntry) -> bool {
    a.0 == h.intent_hash && a.1 == h.checked_hash && a.2 == h.rig_hash
}

fn state_file(project: &Project, name: &str, file: &str) -> PathBuf {
    project.state_dir(name).join(file)
}

/// `last.json`, if readable. A damaged file means no previous verdict (G18).
pub fn read_last_json(project: &Project, name: &str) -> Option<LastJson> {
    let text = std::fs::read_to_string(state_file(project, name, "last.json")).ok()?;
    serde_json::from_str(&text).ok()
}

fn parse_time(s: &str) -> Option<jiff::Timestamp> {
    s.parse().ok()
}

/// The last reading, if it was taken under `hashes` (the previous-verdict rule).
pub fn last_under(project: &Project, name: &str, hashes: &LockEntry) -> Option<Last> {
    last_of(read_last_json(project, name)?, hashes)
}

fn last_of(l: LastJson, hashes: &LockEntry) -> Option<Last> {
    if !same_hashes((&l.intent_hash, &l.checked_hash, &l.rig_hash), hashes) {
        return None;
    }
    Some(Last {
        kind: VerdictKind::parse(&l.verdict)?,
        reason: l.reason,
        read_at: parse_time(&l.read_at)?,
        last_passed_at: l.last_passed_at.as_deref().and_then(parse_time),
        outside_tests: l.outside_tests,
    })
}

/// The verdict that counts for `status` and the exit code: only for an ought whose rig could
/// be hashed, and only if read under the hashes computed now.
pub fn last_that_counts(ws: &Workspace, i: usize, a: &Assessment) -> Option<Last> {
    let current = a.current.as_ref()?;
    last_under(&ws.project, &ws.spec.oughts[i].name, current)
}

/// `ctx.previous_reading` for a reading under `hashes`.
pub fn previous_reading(project: &Project, name: &str, hashes: &LockEntry) -> Option<PreviousData> {
    last_under(project, name, hashes).map(previous_data)
}

fn previous_data(last: Last) -> PreviousData {
    PreviousData {
        verdict_kind: last.kind,
        read_at: TimeData::local(last.read_at),
        last_passed_at: last.last_passed_at.map(TimeData::local),
    }
}

/// The stored value, if written under `hashes`; otherwise nothing is stored.
pub fn read_store(project: &Project, name: &str, hashes: &LockEntry) -> Option<serde_json::Value> {
    store_of(&read_store_json(project, name)?, hashes)
}

fn read_store_json(project: &Project, name: &str) -> Option<StoreJson> {
    let text = std::fs::read_to_string(state_file(project, name, "store.json")).ok()?;
    serde_json::from_str(&text).ok()
}

fn store_of(s: &StoreJson, hashes: &LockEntry) -> Option<serde_json::Value> {
    same_hashes((&s.intent_hash, &s.checked_hash, &s.rig_hash), hashes)
        .then(|| s.stored_value.clone())
}

/// An ought's `last.json` and `store.json` as they were when read, to be taken under its hashes
/// later: what a run's created contexts see of another ought (G3).
pub struct Saved {
    last: Option<LastJson>,
    store: Option<StoreJson>,
}

impl Saved {
    pub fn read(project: &Project, name: &str) -> Saved {
        Saved {
            last: read_last_json(project, name),
            store: read_store_json(project, name),
        }
    }

    pub fn previous_reading(&self, hashes: &LockEntry) -> Option<PreviousData> {
        last_of(self.last.clone()?, hashes).map(previous_data)
    }

    pub fn store(&self, hashes: &LockEntry) -> Option<serde_json::Value> {
        store_of(self.store.as_ref()?, hashes)
    }
}

fn ensure_state_dir(project: &Project, name: &str) -> Result<PathBuf> {
    let dir = project.state_dir(name);
    std::fs::create_dir_all(&dir).map_err(|e| Error::io(&dir, e))?;
    Ok(dir)
}

/// A run keeps each ought it reads locked, an open file, until it has written its results, so
/// on Unix the soft limit on open files (256 by default on macOS, 1024 on Linux) is raised at
/// startup, up to the hard limit and at most 65536: rig commands inherit it, and some programs
/// take a while to close every file it allows.
pub fn raise_open_file_limit() {
    #[cfg(unix)]
    {
        use nix::sys::resource::{Resource, getrlimit, setrlimit};
        let Ok((soft, hard)) = getrlimit(Resource::RLIMIT_NOFILE) else {
            return;
        };
        // macOS may refuse more than OPEN_MAX, 10240.
        for wanted in [65536, 10240] {
            let wanted = hard.min(wanted);
            if wanted <= soft || setrlimit(Resource::RLIMIT_NOFILE, wanted, hard).is_ok() {
                return;
            }
        }
    }
}

/// The ought guard, held until the run has written its results.
pub struct OughtGuard {
    _file: File,
}

/// Takes the ought guard without waiting. `Err(started)` if another run holds it.
pub fn try_take_ought_guard(
    project: &Project,
    name: &str,
) -> Result<std::result::Result<OughtGuard, Option<jiff::Timestamp>>> {
    let dir = ensure_state_dir(project, name)?;
    let path = dir.join(".guard");
    let mut file = open_guard_file(&path)?;
    match file.try_lock() {
        Ok(()) => {
            let _ = file.set_len(0);
            let _ = writeln!(file, "{}", std::process::id());
            Ok(Ok(OughtGuard { _file: file }))
        }
        Err(std::fs::TryLockError::WouldBlock) => {
            let since = std::fs::metadata(&path)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| jiff::Timestamp::try_from(t).ok());
            Ok(Err(since))
        }
        Err(std::fs::TryLockError::Error(e)) => Err(Error::io(&path, e)),
    }
}

/// What a run writes for one ought.
pub struct Outcome<'a> {
    pub hashes: &'a LockEntry,
    /// `None` for a skip: only `last_cue_ms` (and the store) are updated.
    pub reading: Option<ReadingRecord>,
    pub cue_ms: Option<u64>,
    /// The store to save: `Some` only on PASS, FAIL or SKIPPED (G4).
    pub store: Option<serde_json::Value>,
}

pub struct ReadingRecord {
    pub kind: VerdictKind,
    pub reason: String,
    pub probe_ms: Option<u64>,
    pub read_at: jiff::Timestamp,
    pub printed: String,
    pub outside_tests: Vec<String>,
}

/// Writes one ought's results: `last.json`, `last.output`, a history line and the store,
/// each atomically (G17).
pub fn write_outcome(project: &Project, name: &str, o: &Outcome) -> Result<()> {
    let dir = ensure_state_dir(project, name)?;
    let h = o.hashes;
    let previous = read_last_json(project, name);
    match &o.reading {
        Some(r) => {
            let still =
                |l: &LastJson| same_hashes((&l.intent_hash, &l.checked_hash, &l.rig_hash), h);
            let last_passed_at = if r.kind == VerdictKind::Pass {
                Some(r.read_at.to_string())
            } else {
                previous
                    .as_ref()
                    .filter(|l| still(l))
                    .and_then(|l| l.last_passed_at.clone())
            };
            let line = HistoryLine {
                verdict: r.kind.name().into(),
                reason: r.reason.clone(),
                cue_ms: o.cue_ms,
                probe_ms: r.probe_ms,
                read_at: r.read_at.to_string(),
                intent_hash: h.intent_hash.clone(),
                checked_hash: h.checked_hash.clone(),
                rig_hash: h.rig_hash.clone(),
            };
            let recorded = previous.as_ref().map(|l| l.history_length);
            let history = HistoryAppend::new(&dir, recorded, &line)?;
            let last = LastJson {
                verdict: line.verdict.clone(),
                reason: line.reason.clone(),
                read_at: line.read_at.clone(),
                last_passed_at,
                last_cue_ms: o.cue_ms,
                history_length: history.length_after,
                intent_hash: line.intent_hash.clone(),
                checked_hash: line.checked_hash.clone(),
                rig_hash: line.rig_hash.clone(),
                outside_tests: r.outside_tests.clone(),
            };
            write_json(&dir.join("last.json"), &last)?;
            write_if_changed(&dir.join("last.output"), r.printed.as_bytes())?;
            history.write()?;
        }
        None => {
            if let Some(mut l) = previous
                && let Some(ms) = o.cue_ms
            {
                l.last_cue_ms = Some(ms);
                write_json(&dir.join("last.json"), &l)?;
            }
        }
    }
    if let Some(value) = &o.store {
        let s = StoreJson {
            intent_hash: h.intent_hash.clone(),
            checked_hash: h.checked_hash.clone(),
            rig_hash: h.rig_hash.clone(),
            stored_value: value.clone(),
        };
        let text = serde_json::to_string_pretty(&s).expect("serializable");
        write_if_changed(
            &dir.join("store.json"),
            format!(
                "{text}
"
            )
            .as_bytes(),
        )?;
    }
    Ok(())
}

/// Writes `bytes` atomically unless the file already holds exactly them: with thousands of
/// oughts, every file not rewritten counts.
fn write_if_changed(path: &Path, bytes: &[u8]) -> Result<()> {
    if std::fs::read(path).is_ok_and(|old| old == bytes) {
        return Ok(());
    }
    write_atomic(path, bytes)
}

fn write_json(path: &Path, value: &impl Serialize) -> Result<()> {
    let text = serde_json::to_string_pretty(value).expect("serializable");
    write_atomic(path, format!("{text}\n").as_bytes())
}

/// A line to append to `history.jsonl` without opening it for reading: on Windows the virus
/// scanner checks a file opened for reading after it changed, about 5 ms each.
struct HistoryAppend {
    path: PathBuf,
    bytes: Vec<u8>,
    /// The file's length once the line is appended, for `last.json`.
    length_after: u64,
}

impl HistoryAppend {
    /// `recorded` is the length `last.json` recorded with the previous line: none without a
    /// readable `last.json`.
    fn new(dir: &Path, recorded: Option<u64>, line: &HistoryLine) -> Result<HistoryAppend> {
        let path = dir.join("history.jsonl");
        let length = match std::fs::metadata(&path) {
            Ok(m) => m.len(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => 0,
            Err(e) => return Err(Error::io(&path, e)),
        };
        // A crash or an edit can cut the last line short: this one then starts on a line of
        // its own, as it does when the recorded length is unknown. An extra newline only adds a
        // blank line, which reads as nothing.
        let cut = length != 0 && recorded != Some(length);
        let text = serde_json::to_string(line).expect("serializable");
        let bytes = format!("{}{text}\n", if cut { "\n" } else { "" }).into_bytes();
        let length_after = length + bytes.len() as u64;
        Ok(HistoryAppend {
            path,
            bytes,
            length_after,
        })
    }

    fn write(self) -> Result<()> {
        let io = |e| Error::io(&self.path, e);
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .map_err(io)?;
        file.write_all(&self.bytes)
            .and_then(|()| file.sync_all())
            .map_err(io)
    }
}

/// Every readable history line of an ought, oldest first; unreadable lines are skipped with
/// a warning on stderr (G18).
pub fn read_history(project: &Project, name: &str) -> Vec<HistoryLine> {
    let path = state_file(project, name, "history.jsonl");
    // Bytes, not text: a line cut inside a character spoils only that line.
    let Ok(bytes) = std::fs::read(&path) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (n, line) in bytes.split(|&b| b == b'\n').enumerate() {
        if line.trim_ascii().is_empty() {
            continue;
        }
        match serde_json::from_slice::<HistoryLine>(line) {
            Ok(h) => out.push(h),
            Err(_) => eprintln!(
                "warning: skipped unreadable line {} of .oughta/rigs/{name}/state/history.jsonl",
                n + 1
            ),
        }
    }
    out
}

/// The run guard `.oughta/run.guard`.
pub struct RunGuard {
    _file: File,
}

/// Opens a guard file, creating it, without truncating it before it's taken.
fn open_guard_file(path: &Path) -> Result<File> {
    OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(path)
        .map_err(|e| Error::io(path, e))
}

fn open_run_guard(project: &Project) -> Result<File> {
    open_guard_file(&project.run_guard_file())
}

/// `run` and `drill`: shared, waiting while an `oughta lock` holds it. It waits by trying again,
/// so an interrupt ends the wait (G8).
pub fn take_run_guard_shared(
    project: &Project,
    interrupted: &std::sync::atomic::AtomicBool,
) -> Result<RunGuard> {
    let file = open_run_guard(project)?;
    loop {
        match file.try_lock_shared() {
            Ok(()) => return Ok(RunGuard { _file: file }),
            Err(std::fs::TryLockError::WouldBlock) => {}
            Err(std::fs::TryLockError::Error(e)) => {
                return Err(Error::io(project.run_guard_file(), e));
            }
        }
        if interrupted.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(Error::Interrupted);
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

/// `oughta lock`: exclusive, without waiting.
pub fn take_run_guard_exclusive(project: &Project) -> Result<RunGuard> {
    let file = open_run_guard(project)?;
    match file.try_lock() {
        Ok(()) => Ok(RunGuard { _file: file }),
        Err(std::fs::TryLockError::WouldBlock) => Err(Error::RunsInProgress),
        Err(std::fs::TryLockError::Error(e)) => Err(Error::io(project.run_guard_file(), e)),
    }
}

/// G19: refuses unless the rigs' `state/` folders are git-ignored: any rig's, and each existing
/// rig folder's, which a rule naming that one rig can un-ignore.
pub fn ensure_state_ignored(ws: &Workspace) -> Result<()> {
    let rigs = ws.project.rigs_dir();
    let existing = std::fs::read_dir(&rigs)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| e.path());
    let ignored = std::iter::once(rigs.join("any_ought"))
        .chain(existing)
        .all(|rig| ws.ignores.is_ignored(&rig.join("state"), true));
    if ignored {
        Ok(())
    } else {
        Err(Error::StateNotIgnored)
    }
}
