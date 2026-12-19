//! `oughta run` and `oughta drill`: drift → cue → probe → verdict, in parallel.
//!
//! One invocation: take the project lock shared, then load the spec and the lock; hash the
//! boundary (G5); read the state of the other rigs (G3) and work out the drift of the selected
//! oughts and the rigs they load (other rigs' drift is worked out when a rig first asks);
//! read the runnable oughts on all cores, each under its ought lock (cue, unless skipped, then
//! probe or drill cases); kill whatever rigs left running (G7); hash the boundary again,
//! turning every reading into `ERROR` if it changed; only then write the readings and stores
//! (G8); report in spec order.

use std::collections::{HashMap, VecDeque};
use std::io::Write;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde_json::json;

use crate::cli::{DriftName, Format};
use crate::command::ProcessTracker;
use crate::drift::{Assessment, Drift, Workspace};
use crate::error::{Error, Result};
use crate::lock::LockEntry;
use crate::project::Project;
use crate::report::{self, Line, seconds};
use crate::rig::context::{OtherRig, OtherRigs, ReadingEnv, StoreSlot, TimeData};
use crate::rig::{self, DrillOutcome, Failure, INTERRUPTED, Invocation};
use crate::state::{self, Last};
use crate::verdict::VerdictKind;

pub struct Options {
    pub targets: Vec<String>,
    pub skip_cue: bool,
    pub drift: Vec<DriftName>,
    pub verbose: bool,
    pub format: Format,
    /// `oughta drill` instead of `oughta run`.
    pub drill: bool,
}

impl Options {
    fn command(&self) -> &'static str {
        if self.drill { "drill" } else { "run" }
    }
}

/// What happened to one selected concrete ought.
#[derive(Debug, Clone)]
pub enum Outcome {
    /// WIP: never read; counts as not passing while it still has a lock entry.
    Wip,
    /// Drift kept it from being read; `rig_exists` picks the E0201 wording.
    NotRun {
        rig_exists: bool,
    },
    /// Selected with `--drift MISSING`, but there's no rig folder.
    NoRig,
    Orphan,
    /// A fresh verdict.
    Read {
        kind: VerdictKind,
        reason: String,
        cue_ms: Option<u64>,
        probe_ms: Option<u64>,
        printed: String,
    },
    /// The cue said no, or another run is reading it: its last verdict counts.
    Skipped {
        previous: Option<Last>,
        cue_ms: Option<u64>,
        /// `Some` when another run holds the ought: when that run started, if known.
        busy_since: Option<Option<jiff::Timestamp>>,
    },
    /// A drill probe ran its cases. `Err` is why it couldn't run.
    Drilled {
        result: std::result::Result<Vec<rig::Mismatch>, String>,
        printed: String,
    },
}

#[derive(Debug, Clone)]
pub struct Row {
    pub name: String,
    pub drift: Drift,
    pub outcome: Outcome,
}

impl Outcome {
    /// Whether the ought's rig folder exists, as far as the drift message goes.
    fn rig_exists(&self) -> bool {
        match self {
            Outcome::NotRun { rig_exists } => *rig_exists,
            Outcome::NoRig => false,
            _ => true,
        }
    }
}

impl Row {
    /// Whether this row counts toward the exit code at all.
    fn counts(&self) -> bool {
        !matches!(
            (&self.outcome, &self.drift),
            (
                Outcome::Wip,
                Drift::Wip {
                    still_locked: false,
                    ..
                }
            )
        )
    }

    /// Whether this row is verified: everything that counts must be.
    fn passing(&self) -> bool {
        if self.drift != Drift::Ok {
            return false;
        }
        match &self.outcome {
            Outcome::Read { kind, .. } => *kind == VerdictKind::Pass,
            Outcome::Skipped { previous, .. } => previous
                .as_ref()
                .is_some_and(|p| p.kind == VerdictKind::Pass),
            Outcome::Drilled { result, .. } => result.as_ref().is_ok_and(|m| m.is_empty()),
            _ => false,
        }
    }
}

/// Everything started by rigs during this run, for Ctrl-C (G8).
static TRACKER: OnceLock<Arc<ProcessTracker>> = OnceLock::new();

pub fn tracker() -> Arc<ProcessTracker> {
    TRACKER
        .get_or_init(|| {
            let t = Arc::new(ProcessTracker::default());
            let handler = t.clone();
            let _ = ctrlc::set_handler(move || {
                INTERRUPTED.store(true, Ordering::SeqCst);
                handler.kill_all();
            });
            t
        })
        .clone()
}

/// A finished reading waiting to be written at the end of the run.
struct Pending {
    name: String,
    hashes: LockEntry,
    reading: Option<state::ReadingRecord>,
    cue_ms: Option<u64>,
    store: Option<serde_json::Value>,
}

/// What a worker produces for one ought.
struct Done {
    outcome: Outcome,
    pending: Option<Pending>,
    _lock: Option<state::OughtLock>,
}

pub fn run(project: Project, opts: &Options, out: &mut dyn Write) -> Result<u8> {
    let started = Instant::now();
    project.refuse_if_nested(opts.command())?;
    for d in &opts.drift {
        if matches!(d, DriftName::Wip | DriftName::Broken | DriftName::Orphan) {
            return Err(Error::DriftNotRunnable(d.as_str()));
        }
    }
    let _project_lock = state::lock_project_shared(&project)?;
    // Loaded under the project lock, so a run that waited for `oughta lock` sees what it locked.
    let shared = Arc::new(Workspace::load(project)?);
    let ws = &*shared;
    state::ensure_state_ignored(ws)?;
    let selected = ws.spec.resolve(&opts.targets)?;
    let named: Vec<usize> = ws.spec.target_indexes(&opts.targets)?;

    // Hashed before drift is worked out: a rig changed after its drift was worked out shows up
    // as a boundary change, never as a reading recorded under the hashes of the rig as it was.
    let before = crate::hash::boundary(&ws.project.root, &ws.ignores);
    // The other rigs as of the start of the run (G3), and the drift of the selected oughts.
    let others = Arc::new(Others::new(shared.clone(), true));
    let assessments = ws.assess_with_loaded(&selected);
    others.assessed(&assessments);

    let mut rows: Vec<Option<Row>> = vec![None; selected.len()];
    let mut queue = VecDeque::new();
    for (slot, &i) in selected.iter().enumerate() {
        let a = &assessments[&i];
        let name = ws.spec.oughts[i].name.clone();
        let row = |outcome| Row {
            name: name.clone(),
            drift: a.drift.clone(),
            outcome,
        };
        let eligible = match &a.drift {
            Drift::Ok => true,
            Drift::Missing => opts.drift.contains(&DriftName::Missing),
            Drift::Stale { .. } => opts.drift.contains(&DriftName::Stale),
            Drift::Modified => opts.drift.contains(&DriftName::Modified),
            _ => false,
        };
        rows[slot] = Some(match &a.drift {
            Drift::Wip { still_locked, .. } => {
                if !*still_locked && !named.contains(&i) {
                    continue;
                }
                row(Outcome::Wip)
            }
            _ if !eligible => row(Outcome::NotRun {
                rig_exists: a.rig_exists,
            }),
            _ if !a.rig_exists => row(Outcome::NoRig),
            _ => {
                queue.push_back(slot);
                continue;
            }
        });
    }
    let mut orphan_rows = Vec::new();
    if opts.targets.is_empty() {
        for name in ws.orphans() {
            orphan_rows.push(Row {
                name,
                drift: Drift::Orphan,
                outcome: Outcome::Orphan,
            });
        }
    }

    let tracker = tracker();
    let env_base = EnvBase {
        now: TimeData::local(jiff::Timestamp::now()),
        minimal_env: crate::command::minimal_environment(),
    };
    let results: Mutex<HashMap<usize, Done>> = Mutex::new(HashMap::new());
    let queue = Mutex::new(queue);
    let workers = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .min(queue.lock().unwrap().len())
        .max(1);
    std::thread::scope(|scope| {
        for _ in 0..workers {
            std::thread::Builder::new()
                .stack_size(crate::STACK_SIZE)
                .spawn_scoped(scope, || {
                    loop {
                        let Some(slot) = queue.lock().unwrap().pop_front() else {
                            break;
                        };
                        let i = selected[slot];
                        let done =
                            read_one(ws, opts, i, &assessments[&i], &env_base, &tracker, &others);
                        results.lock().unwrap().insert(slot, done);
                    }
                })
                .expect("spawn worker");
        }
    });
    tracker.kill_all();
    let results = results.into_inner().unwrap();
    let after = crate::hash::boundary(&ws.project.root, &ws.ignores);
    let modified = before != after;
    // Every ought lock is held until all the results are written.
    let mut locks = Vec::new();
    let mut pending_all = Vec::new();
    for (slot, done) in results {
        let Done {
            mut outcome,
            mut pending,
            _lock: lock,
        } = done;
        locks.push(lock);
        if modified {
            pending = None;
            outcome = match outcome {
                Outcome::Read {
                    cue_ms,
                    probe_ms,
                    printed,
                    ..
                } => Outcome::Read {
                    kind: VerdictKind::Error,
                    reason: "boundary modified during the run".into(),
                    cue_ms,
                    probe_ms,
                    printed,
                },
                Outcome::Drilled { printed, .. } => Outcome::Drilled {
                    result: Err("boundary modified during the run".into()),
                    printed,
                },
                // Its cue ran in this run, so it may be what changed the boundary.
                Outcome::Skipped {
                    cue_ms,
                    busy_since: None,
                    ..
                } => Outcome::Read {
                    kind: VerdictKind::Error,
                    reason: "boundary modified during the run".into(),
                    cue_ms,
                    probe_ms: None,
                    printed: String::new(),
                },
                other => other,
            };
        }
        pending_all.extend(pending);
        let i = selected[slot];
        rows[slot] = Some(Row {
            name: ws.spec.oughts[i].name.clone(),
            drift: assessments[&i].drift.clone(),
            outcome,
        });
    }
    let pending: Vec<&Pending> = pending_all.iter().collect();
    write_readings(&ws.project, &pending, &INTERRUPTED)?;
    drop(locks);

    let mut rows: Vec<Row> = rows.into_iter().flatten().collect();
    rows.extend(orphan_rows);
    let counted: Vec<&Row> = rows.iter().filter(|r| r.counts()).collect();
    let all_pass = counted.iter().all(|r| r.passing());
    let code = if counted.is_empty() {
        u8::from(!opts.targets.is_empty())
    } else {
        u8::from(!all_pass)
    };
    let summary = summary(&rows, &opts.targets, started.elapsed());
    match opts.format {
        Format::Human => human(out, &rows, opts, &summary)?,
        Format::Json => {
            let doc = json!({
                "oughts": rows.iter().map(json_row).collect::<Vec<_>>(),
                "summary": summary,
                "exit_code": code,
            });
            writeln!(out, "{}", serde_json::to_string_pretty(&doc).unwrap())
                .map_err(|e| Error::io("<stdout>", e))?;
        }
    }
    Ok(code)
}

/// Writes the finished readings, unless the run was interrupted. Checked here, after the final
/// boundary hash and just before writing, so an interrupt that comes while the boundary is
/// hashed still writes nothing (G8). Every reading that can be written is, even after one
/// fails: then the first failure.
fn write_readings(
    project: &Project,
    pending: &[&Pending],
    interrupted: &std::sync::atomic::AtomicBool,
) -> Result<()> {
    if interrupted.load(Ordering::SeqCst) {
        return Err(Error::Interrupted);
    }
    // Each ought's files are its own, so they're written on all cores.
    let written = crate::drift::par_map(pending.len(), |k| {
        let p = pending[k];
        state::write_outcome(
            project,
            &p.name,
            &state::Outcome {
                hashes: &p.hashes,
                reading: p.reading.as_ref().map(|r| state::ReadingRecord {
                    kind: r.kind,
                    reason: r.reason.clone(),
                    probe_ms: r.probe_ms,
                    read_at: r.read_at,
                    printed: r.printed.clone(),
                }),
                cue_ms: p.cue_ms,
                store: p.store.clone(),
            },
        )
    });
    written.into_iter().collect::<Result<Vec<()>>>().map(|_| ())
}

struct EnvBase {
    now: TimeData,
    minimal_env: Vec<(std::ffi::OsString, std::ffi::OsString)>,
}

/// Other rigs for `create_ctx_for_rig`, as of the start of the run (G3). Their state is read
/// when the run starts. Their drift, which only the boundary decides (G5), is worked out when a
/// rig first asks for them, unless it already was.
pub struct Others {
    ws: Arc<Workspace>,
    /// Each concrete ought's state files as read when the run started; none where created
    /// contexts see no state (drill gates).
    saved: HashMap<String, state::Saved>,
    /// The hashes of each ought worked out so far, or why its rig can't be used; each is worked
    /// out once, however many rigs ask at the same time.
    found: Mutex<HashMap<String, Arc<OnceLock<Usable>>>>,
}

type Usable = std::result::Result<LockEntry, String>;

impl Others {
    pub fn new(ws: Arc<Workspace>, with_state: bool) -> Others {
        let mut names: Vec<&str> = Vec::new();
        if with_state {
            let concrete = ws.spec.concrete().into_iter();
            names.extend(concrete.map(|i| ws.spec.oughts[i].name.as_str()));
        }
        let saved = crate::drift::par_map(names.len(), |k| {
            (
                names[k].to_string(),
                state::Saved::read(&ws.project, names[k]),
            )
        });
        let saved = saved.into_iter().collect();
        Others {
            ws,
            saved,
            found: Mutex::new(HashMap::new()),
        }
    }

    /// Oughts whose drift is already worked out.
    pub fn assessed(&self, assessments: &HashMap<usize, Assessment>) {
        let mut found = self.found.lock().unwrap();
        for (&i, a) in assessments {
            let name = &self.ws.spec.oughts[i].name;
            found.insert(name.clone(), Arc::new(OnceLock::from(usable(name, a))));
        }
    }

    /// `oughta lock` just locked `name` under `hashes`: from now on it counts as `OK`, so the
    /// rigs that load it can use it in their drill cases.
    pub fn locked(&self, name: &str, hashes: &LockEntry) {
        let entry = Arc::new(OnceLock::from(Ok(hashes.clone())));
        self.found.lock().unwrap().insert(name.to_string(), entry);
    }
}

/// The hashes of an ought whose rig can be used: one with drift `OK`.
fn usable(name: &str, a: &Assessment) -> Usable {
    match (&a.drift, &a.current) {
        (Drift::Ok, Some(h)) => Ok(h.clone()),
        (d, _) => Err(format!(
            "`{name}` has drift {}, so its rig can't be used: only oughts with drift OK can",
            d.name()
        )),
    }
}

impl OtherRigs for Others {
    fn lookup(&self, name: &str) -> std::result::Result<OtherRig, String> {
        let ws = &self.ws;
        let Some(i) = ws
            .spec
            .index_of(name)
            .filter(|&i| ws.spec.oughts[i].is_concrete())
        else {
            return Err(format!("`{name}` is not a concrete ought in the spec"));
        };
        let cell = self
            .found
            .lock()
            .unwrap()
            .entry(name.into())
            .or_default()
            .clone();
        let hashes = cell.get_or_init(|| usable(name, &ws.assess(i))).clone()?;
        let saved = self.saved.get(name);
        Ok(OtherRig {
            previous: saved.and_then(|s| s.previous_reading(&hashes)),
            store: saved.and_then(|s| s.store(&hashes)),
        })
    }
}

fn ms(d: Duration) -> u64 {
    d.as_millis() as u64
}

fn read_one(
    ws: &Workspace,
    opts: &Options,
    i: usize,
    a: &Assessment,
    base: &EnvBase,
    tracker: &Arc<ProcessTracker>,
    others: &Arc<Others>,
) -> Done {
    let name = ws.spec.oughts[i].name.clone();
    let hashes = a.current.clone().expect("runnable oughts are hashed");
    let make_env = |in_drill| {
        Arc::new(ReadingEnv {
            project_root: ws.project.root.clone(),
            now: base.now.clone(),
            tracker: tracker.clone(),
            minimal_env: base.minimal_env.clone(),
            other_rigs: Some(others.clone() as Arc<dyn OtherRigs>),
            in_drill,
        })
    };
    // A drill probe records nothing, so it needs no ought lock and no state.
    let mut fallback_limit = None;
    if opts.drill {
        let inv = Invocation {
            ws,
            i,
            env: make_env(true),
            previous: None,
            store: Arc::new(Mutex::new(StoreSlot::default())),
        };
        match inv.drill() {
            DrillOutcome::Ran(result, printed) => {
                return Done {
                    outcome: Outcome::Drilled {
                        result: result.map_err(|f| f.message()),
                        printed,
                    },
                    pending: None,
                    _lock: None,
                };
            }
            // A real reading, under the drill deadline, never running the cue.
            DrillOutcome::NoDrillProbe => fallback_limit = Some(rig::DRILL_TIMEOUT),
        }
    }
    let lock = match state::try_lock_ought(&ws.project, &name) {
        Ok(Ok(lock)) => lock,
        Ok(Err(since)) => {
            return Done {
                outcome: Outcome::Skipped {
                    previous: state::last_under(&ws.project, &name, &hashes),
                    cue_ms: None,
                    busy_since: Some(since),
                },
                pending: None,
                _lock: None,
            };
        }
        Err(e) => {
            return Done {
                outcome: Outcome::Read {
                    kind: VerdictKind::Error,
                    reason: e.to_string(),
                    cue_ms: None,
                    probe_ms: None,
                    printed: String::new(),
                },
                pending: None,
                _lock: None,
            };
        }
    };
    let previous = state::previous_reading(&ws.project, &name, &hashes);
    let store = Arc::new(Mutex::new(StoreSlot {
        value: state::read_store(&ws.project, &name, &hashes),
        written: false,
    }));
    let read_at = jiff::Timestamp::now();
    let inv = Invocation {
        ws,
        i,
        env: make_env(false),
        previous,
        store: store.clone(),
    };
    let mut done = Done {
        outcome: Outcome::Wip,
        pending: None,
        _lock: Some(lock),
    };
    let skip_cue = opts.skip_cue || opts.drill;
    let r = inv.read(skip_cue, fallback_limit);
    let cue_ms = r.cue.as_ref().map(|c| ms(c.elapsed));
    let store_value = |store: &Arc<Mutex<StoreSlot>>| {
        let s = store.lock().unwrap();
        s.written.then(|| s.value.clone()).flatten()
    };
    let record = |kind: VerdictKind,
                  reason: String,
                  probe_ms: Option<u64>,
                  printed: String,
                  keep_store: bool| {
        (
            Outcome::Read {
                kind,
                reason: reason.clone(),
                cue_ms,
                probe_ms,
                printed: printed.clone(),
            },
            Pending {
                name: name.clone(),
                hashes: hashes.clone(),
                reading: Some(state::ReadingRecord {
                    kind,
                    reason,
                    probe_ms,
                    read_at,
                    printed,
                }),
                cue_ms,
                store: if keep_store {
                    store_value(&store)
                } else {
                    None
                },
            },
        )
    };
    match (&r.cue, &r.probe) {
        (Some(c), _) if c.result.is_err() => {
            let reason = match c.result.as_ref().unwrap_err() {
                Failure::Timeout => format!(
                    "E0420: the cue for {name} took over 1s. Cues must be very fast; move slow work into the probe"
                ),
                other => other.message(),
            };
            let (o, p) = record(VerdictKind::Error, reason, None, r.printed.clone(), false);
            done.outcome = o;
            done.pending = Some(p);
        }
        (Some(c), None) if c.result == Ok(false) => {
            done.outcome = Outcome::Skipped {
                previous: state::last_under(&ws.project, &name, &hashes),
                cue_ms,
                busy_since: None,
            };
            done.pending = Some(Pending {
                name: name.clone(),
                hashes: hashes.clone(),
                reading: None,
                cue_ms,
                store: store_value(&store),
            });
        }
        (_, Some(p)) => {
            let probe_ms = Some(ms(p.elapsed));
            let (kind, reason) = match &p.result {
                Ok((k, reason)) => (*k, reason.clone()),
                Err(f) => (VerdictKind::Error, f.message()),
            };
            let keep = matches!(kind, VerdictKind::Pass | VerdictKind::Fail);
            let (o, pending) = record(kind, reason.clone(), probe_ms, r.printed.clone(), keep);
            done.outcome = o;
            // A drill fallback stopped by the drill limit isn't recorded.
            if !matches!(p.result, Err(Failure::DrillTimeout)) {
                done.pending = Some(pending);
            }
        }
        _ => {
            let (o, p) = record(
                VerdictKind::Error,
                "the rig produced no reading".into(),
                None,
                r.printed.clone(),
                false,
            );
            done.outcome = o;
            done.pending = Some(p);
        }
    }
    done
}

/// The coded explanation of why a drifted ought wasn't read, and what to do.
pub fn drift_message(name: &str, drift: &Drift, rig_exists: bool) -> String {
    match drift {
        Drift::Missing if !rig_exists => format!(
            "E0201: {name} is MISSING: it has no rig yet. Build .oughta/rigs/{name}/rig.star, then run: oughta lock {name}"
        ),
        Drift::Missing => format!(
            "E0201: {name} is MISSING: its rig isn't locked yet. Check it with its drill cases, then run: oughta lock {name}"
        ),
        Drift::Wip {
            still_locked: true, ..
        } => format!(
            "E0202: {name} is WIP but still locked, so it counts as not passing. Run: oughta lock {name}"
        ),
        Drift::Wip { .. } => String::new(),
        Drift::Stale { intent, when } => {
            let rebuild = match (intent, when) {
                (true, true) => "Rebuild the probe and the cue",
                (true, false) => "Rebuild the probe",
                _ => "Rebuild the cue",
            };
            format!(
                "E0203: {name} is STALE: its {} since it was locked. {rebuild}, then run: oughta lock {name}",
                crate::drift::stale_what(*intent, *when)
            )
        }
        Drift::Modified => format!(
            "E0204: {name} is MODIFIED: its rig changed since it was locked. Review the change, then run: oughta lock {name}"
        ),
        Drift::Broken(why) => format!(
            "E0205: {name} is BROKEN: {why}. Fix .oughta/rigs/{name}/, then run: oughta lock {name}"
        ),
        Drift::Orphan => format!(
            "E0206: {name} is an ORPHAN: it has a lock entry or rig folder but isn't a concrete ought. Run: oughta lock"
        ),
        Drift::Ok => String::new(),
    }
}

fn run_anyway(name: &str, drift: &Drift, opts: &Options) -> Option<String> {
    let status = drift.name();
    match drift {
        Drift::Missing | Drift::Stale { .. } | Drift::Modified => {
            let skip = if opts.drill { "" } else { " --skip-cue" };
            Some(format!(
                "To {} it anyway: oughta {} {name}{skip} --drift {status}",
                opts.command(),
                opts.command()
            ))
        }
        _ => None,
    }
}

/// An ERROR's reason as shown under it: in parentheses when it's one line.
fn error_reason(reason: &str) -> String {
    if reason.contains('\n') {
        reason.to_string()
    } else {
        format!("({reason})")
    }
}

fn human(out: &mut dyn Write, rows: &[Row], opts: &Options, summary: &str) -> Result<()> {
    let mut lines = Vec::new();
    for row in rows {
        let name = &row.name;
        let mut line = match &row.outcome {
            Outcome::Wip => {
                let mut l = Line::wip(name, 0, &row.drift.detail());
                if let Drift::Wip {
                    still_locked: true, ..
                } = row.drift
                {
                    l.extra.push(drift_message(name, &row.drift, true));
                }
                l
            }
            Outcome::NotRun { .. } | Outcome::NoRig | Outcome::Orphan => {
                let rig_exists = row.outcome.rig_exists();
                let mut l = Line::drift(row.drift.name(), name, 0, &row.drift.detail());
                l.extra.push(drift_message(name, &row.drift, rig_exists));
                if matches!(row.outcome, Outcome::NotRun { .. })
                    && let Some(hint) = run_anyway(name, &row.drift, opts)
                {
                    l.extra.push(hint);
                }
                l
            }
            Outcome::Read {
                kind,
                reason,
                cue_ms,
                probe_ms,
                printed,
            } => {
                let mut detail = probe_ms.map(seconds).unwrap_or_default();
                if opts.verbose
                    && let Some(c) = cue_ms
                {
                    detail.push_str(&format!(" · cue {c}ms"));
                }
                if row.drift != Drift::Ok {
                    detail.push_str(&format!(" · drift {}", row.drift.name()));
                }
                let mut l = Line::verdict(*kind, name, 0, detail.trim_start_matches(" · "));
                if !reason.is_empty() {
                    let reason = if *kind == VerdictKind::Error {
                        error_reason(reason)
                    } else {
                        reason.clone()
                    };
                    l.extra.push(reason);
                }
                let show = opts.verbose || matches!(kind, VerdictKind::Fail | VerdictKind::Error);
                if show && !printed.trim().is_empty() {
                    l.extra.push(format!("output:\n{}", printed.trim_end()));
                }
                l
            }
            Outcome::Skipped {
                previous,
                cue_ms,
                busy_since,
            } => {
                let mut why = match busy_since {
                    Some(since) => format!(
                        "being read by another run{}",
                        since
                            .map(|s| format!(" (started {})", report::ago(&s)))
                            .unwrap_or_default()
                    ),
                    None => "cue skipped".to_string(),
                };
                if opts.verbose
                    && let Some(c) = cue_ms
                {
                    why.push_str(&format!(" · cue {c}ms"));
                }
                match previous {
                    Some(p) => {
                        // Read with --drift: it doesn't count, whatever it shows.
                        if row.drift != Drift::Ok {
                            why.push_str(&format!(" · drift {}", row.drift.name()));
                        }
                        let mut l = Line::verdict(
                            p.kind,
                            name,
                            0,
                            &format!("last reading {} · {why}", report::ago(&p.read_at)),
                        );
                        if p.kind != VerdictKind::Pass && !p.reason.is_empty() {
                            l.extra.push(if p.kind == VerdictKind::Error {
                                error_reason(&p.reason)
                            } else {
                                p.reason.clone()
                            });
                        }
                        l
                    }
                    None => {
                        let mut l = Line::plain("?", "NOT READ", name, 0, &why);
                        let drift = match &row.drift {
                            Drift::Ok => String::new(),
                            d => format!(" --drift {}", d.name()),
                        };
                        // A busy ought would only be busy again: its reading is the other run's.
                        l.extra.push(if busy_since.is_some() {
                            format!(
                                "no reading under the current rig yet: when the other run is done, run: oughta run {name}{drift}"
                            )
                        } else {
                            format!(
                                "no reading under the current rig: oughta run {name} --skip-cue{drift}"
                            )
                        });
                        l
                    }
                }
            }
            Outcome::Drilled { result, printed } => {
                let mut l = match result {
                    Ok(m) if m.is_empty() => {
                        let mut l = Line::verdict(VerdictKind::Pass, name, 0, "");
                        l.label = "DRILL PASS".into();
                        l
                    }
                    Ok(m) => {
                        let mut l = Line::verdict(VerdictKind::Fail, name, 0, "");
                        l.label = "DRILL FAIL".into();
                        for mismatch in m {
                            l.extra.push(mismatch.describe());
                        }
                        l
                    }
                    Err(e) => {
                        let mut l = Line::verdict(VerdictKind::Error, name, 0, "");
                        l.extra.push(error_reason(e));
                        l
                    }
                };
                let failing = !result.as_ref().is_ok_and(|m| m.is_empty());
                if (opts.verbose || failing) && !printed.trim().is_empty() {
                    l.extra.push(format!("output:\n{}", printed.trim_end()));
                }
                l
            }
        };
        if matches!(row.outcome, Outcome::Drilled { .. }) && row.drift != Drift::Ok {
            line.detail = format!("drift {}", row.drift.name());
        }
        lines.push(line);
    }
    if !lines.is_empty() {
        lines.push(Line::note(""));
    }
    lines.push(Line::note(summary));
    report::print_lines(out, &lines)
}

/// `2 passed, 1 failed, 1 stale · 5.3s total`, or `nothing checked`.
fn summary(rows: &[Row], targets: &[String], elapsed: Duration) -> String {
    let mut counts: Vec<(String, usize)> = Vec::new();
    let mut bump = |label: String| match counts.iter_mut().find(|(l, _)| *l == label) {
        Some((_, n)) => *n += 1,
        None => counts.push((label, 1)),
    };
    let mut any = false;
    for r in rows.iter().filter(|r| r.counts()) {
        any = true;
        let label = match (&r.outcome, &r.drift) {
            (Outcome::Wip, _) => "still locked WIP".to_string(),
            (_, d) if *d != Drift::Ok => d.name().to_lowercase(),
            _ => outcome_label(r),
        };
        bump(label);
    }
    if !any {
        return if targets.is_empty() {
            "nothing checked".into()
        } else {
            "nothing checked: all targets are WIP".into()
        };
    }
    let parts: Vec<String> = counts.iter().map(|(l, n)| format!("{n} {l}")).collect();
    format!("{} · {} total", parts.join(", "), seconds(ms(elapsed)))
}

fn outcome_label(r: &Row) -> String {
    match &r.outcome {
        Outcome::Read { kind, .. } => kind_label(*kind),
        Outcome::Skipped {
            previous: Some(p), ..
        } => kind_label(p.kind),
        Outcome::Skipped { previous: None, .. } => "not read".into(),
        Outcome::Drilled { result: Ok(m), .. } if m.is_empty() => "drill passed".into(),
        Outcome::Drilled { result: Ok(_), .. } => "drill failed".into(),
        Outcome::Drilled { result: Err(_), .. } => "errors".into(),
        _ => "other".into(),
    }
}

fn kind_label(k: VerdictKind) -> String {
    match k {
        VerdictKind::Pass => "passed",
        VerdictKind::Fail => "failed",
        VerdictKind::Unknown => "unknown",
        VerdictKind::Error => "errors",
    }
    .into()
}

fn json_row(r: &Row) -> serde_json::Value {
    let mut v = json!({ "name": r.name, "drift": r.drift.name(), "passing": r.passing() });
    let m = v.as_object_mut().unwrap();
    let mut set = |k: &str, x: serde_json::Value| {
        m.insert(k.into(), x);
    };
    match &r.outcome {
        Outcome::Wip | Outcome::NotRun { .. } | Outcome::NoRig | Outcome::Orphan => {
            set("result", json!("not_run"));
            let message = drift_message(&r.name, &r.drift, r.outcome.rig_exists());
            if !message.is_empty() {
                set("code", json!(message[..5]));
                set("message", json!(message[7..]));
            }
        }
        Outcome::Read {
            kind,
            reason,
            cue_ms,
            probe_ms,
            printed,
        } => {
            set("result", json!("read"));
            set("verdict", json!(kind.name()));
            set("reason", json!(reason));
            set("cue_ms", json!(cue_ms));
            set("probe_ms", json!(probe_ms));
            set("output", json!(printed));
        }
        Outcome::Skipped {
            previous,
            cue_ms,
            busy_since,
        } => {
            set(
                "result",
                json!(if busy_since.is_some() {
                    "busy"
                } else {
                    "skipped"
                }),
            );
            set("verdict", json!(previous.as_ref().map(|p| p.kind.name())));
            set(
                "read_at",
                json!(previous.as_ref().map(|p| p.read_at.to_string())),
            );
            set("cue_ms", json!(cue_ms));
        }
        Outcome::Drilled { result, printed } => {
            set("result", json!("drilled"));
            set("output", json!(printed));
            match result {
                Ok(mm) => {
                    set(
                        "drill",
                        json!(if mm.is_empty() {
                            "DRILL PASS"
                        } else {
                            "DRILL FAIL"
                        }),
                    );
                    set(
                        "mismatches",
                        json!(
                            mm.iter()
                                .map(|m| json!({
                                    "case": m.case,
                                    "expected": m.expected.name(),
                                    "got": m.got.name(),
                                    "reason": m.reason,
                                }))
                                .collect::<Vec<_>>()
                        ),
                    );
                }
                Err(e) => {
                    set("drill", json!("ERROR"));
                    set("reason", json!(e));
                }
            }
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interrupt_before_writing_writes_nothing() {
        // The flag is read as the readings are about to be written, after the final boundary
        // hash: an interrupt up to then writes nothing.
        let dir = tempfile::tempdir().unwrap();
        let project = Project {
            root: dir.path().to_path_buf(),
        };
        let pending = Pending {
            name: "x".into(),
            hashes: LockEntry {
                intent_hash: "i".into(),
                when_hash: "w".into(),
                rig_hash: "r".into(),
            },
            reading: Some(state::ReadingRecord {
                kind: VerdictKind::Pass,
                reason: String::new(),
                probe_ms: Some(1),
                read_at: jiff::Timestamp::now(),
                printed: String::new(),
            }),
            cue_ms: None,
            store: None,
        };
        let last = project.state_dir("x").join("last.json");
        let interrupted = std::sync::atomic::AtomicBool::new(true);
        let result = write_readings(&project, &[&pending], &interrupted);
        assert!(matches!(result, Err(Error::Interrupted)), "{result:?}");
        assert!(!last.exists());
        interrupted.store(false, Ordering::SeqCst);
        write_readings(&project, &[&pending], &interrupted).unwrap();
        assert!(last.exists());
    }

    #[test]
    fn probe_times_in_tenths_of_seconds() {
        assert_eq!(seconds(0), "0.0s");
        assert_eq!(seconds(40), "0.0s");
        assert_eq!(seconds(60), "0.1s");
        assert_eq!(seconds(1234), "1.2s");
        assert_eq!(seconds(1260), "1.3s");
        assert_eq!(seconds(61_000), "61.0s");
        // Halves round up, whether or not a float can hold them exactly.
        for (ms, shown) in [
            (50, "0.1s"),
            (150, "0.2s"),
            (250, "0.3s"),
            (350, "0.4s"),
            (1250, "1.3s"),
            (149, "0.1s"),
            (u64::MAX, "18446744073709551.6s"),
        ] {
            assert_eq!(seconds(ms), shown, "{ms}");
        }
    }
}
