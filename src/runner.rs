//! `oughta run` and `oughta drill`: drift → cue → probe → verdict, in parallel.
//!
//! One invocation: take the run guard shared, then load the spec and the lock; hash the
//! boundary (G5); read the state of the other rigs (G3) and work out the drift of the selected
//! oughts and the rigs they load (other rigs' drift is worked out when a rig first asks);
//! read the runnable oughts on all cores, each under its ought guard (cue, unless skipped, then
//! probe or drill cases); kill whatever rigs left running (G7); read again, one at a time, the
//! oughts whose cue ran over its limit; hash the boundary again, turning every reading into
//! `ERROR` if it changed; only then write the readings and stores (G8); report in spec order.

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
use crate::rig::fixture::SharedFixtures;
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
        /// The tests outside the boundary its probe ran (`rig::outside_tests`).
        outside_tests: Vec<String>,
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
    guard: Option<state::OughtGuard>,
    /// Its cue ran over its time limit: the reading is tried once more on its own.
    cue_timed_out: bool,
}

pub fn run(project: Project, opts: &Options, out: &mut dyn Write) -> Result<u8> {
    let started = Instant::now();
    project.refuse_if_nested(opts.command())?;
    for d in &opts.drift {
        if matches!(
            d,
            DriftName::Ok | DriftName::Wip | DriftName::Broken | DriftName::Orphan
        ) {
            return Err(Error::DriftNotRunnable(d.as_str()));
        }
    }
    // From here on, Ctrl-C is an interrupt (G8), also while waiting for the run guard.
    let tracker = tracker();
    let _run_guard = state::take_run_guard_shared(&project, &INTERRUPTED)?;
    // Loaded under the run guard, so a run that waited for `oughta lock` sees what it locked.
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

    // An interrupt while the boundary was hashed or drift worked out: nothing to read.
    if INTERRUPTED.load(Ordering::SeqCst) {
        return Err(Error::Interrupted);
    }
    let now = TimeData::local(jiff::Timestamp::now());
    let minimal_env = crate::command::minimal_environment();
    // `oughta drill` runs no shared fixture.
    let fixtures = (!opts.drill).then(|| {
        let env = Arc::new(ReadingEnv {
            project_root: ws.project.root.clone(),
            now: now.clone(),
            tracker: tracker.clone(),
            minimal_env: minimal_env.clone(),
            other_rigs: None,
            in_drill: false,
            fixtures: None,
            outside_tests: Mutex::default(),
        });
        SharedFixtures::new(shared.clone(), env)
    });
    let env_base = EnvBase {
        now,
        minimal_env,
        fixtures,
    };
    // Every fixture still being created ends before the processes rigs started are killed and
    // the boundary is hashed again (G5).
    let finish_fixtures = || {
        if let Some(f) = &env_base.fixtures {
            f.finish();
        }
    };
    let results: Mutex<HashMap<usize, Done>> = Mutex::new(HashMap::new());
    let queue = Mutex::new(queue);
    let workers = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .min(queue.lock().unwrap().len())
        .max(1);
    crate::drift::on_threads(workers, crate::STACK_SIZE, || {
        loop {
            let Some(slot) = queue.lock().unwrap().pop_front() else {
                break;
            };
            let i = selected[slot];
            let done = read_one(ws, opts, i, &assessments[&i], &env_base, &tracker, &others);
            results.lock().unwrap().insert(slot, done);
        }
    });
    finish_fixtures();
    tracker.kill_all();
    // In the spec's order, so that of several readings that can't be written, the same one is
    // reported every time.
    let mut results: Vec<(usize, Done)> = results.into_inner().unwrap().into_iter().collect();
    results.sort_by_key(|(slot, _)| *slot);
    // A cue over its limit may only have met a busy machine: it's read again, one at a time with
    // nothing else of this run running, still under its ought guard. Only the second try counts.
    for (slot, done) in &mut results {
        if !done.cue_timed_out || INTERRUPTED.load(Ordering::SeqCst) {
            continue;
        }
        let i = selected[*slot];
        let guard = done.guard.take().expect("a read ought holds its guard");
        *done = read_guarded(
            ws,
            opts,
            i,
            &assessments[&i],
            &env_base,
            &tracker,
            &others,
            guard,
        );
        finish_fixtures();
        tracker.kill_all();
    }
    // Every ought guard is held until all the results are written.
    let mut guards = Vec::new();
    let mut pending_all = Vec::new();
    let mut outcomes = Vec::new();
    for (slot, done) in results {
        let Done {
            outcome,
            pending,
            guard,
            ..
        } = done;
        guards.push(guard);
        pending_all.extend(pending);
        outcomes.push((slot, outcome));
    }
    let pending: Vec<&Pending> = pending_all.iter().collect();
    let modified = write_unless_modified(
        &ws.project,
        &pending,
        &before,
        || crate::hash::boundary(&ws.project.root, &ws.ignores),
        &INTERRUPTED,
    )?;
    drop(guards);
    for (slot, mut outcome) in outcomes {
        if modified {
            outcome = match outcome {
                Outcome::Read {
                    cue_ms,
                    probe_ms,
                    printed,
                    outside_tests,
                    ..
                } => Outcome::Read {
                    kind: VerdictKind::Error,
                    reason: "boundary modified during the run".into(),
                    cue_ms,
                    probe_ms,
                    printed,
                    outside_tests,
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
                    outside_tests: Vec::new(),
                },
                other => other,
            };
        }
        let i = selected[slot];
        rows[slot] = Some(Row {
            name: ws.spec.oughts[i].name.clone(),
            drift: assessments[&i].drift.clone(),
            outcome,
        });
    }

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
/// Hashes the boundary again with `hash_boundary`, then writes the readings `pending` unless the
/// hash differs from `before`: whether it did. An interrupt at any point before the writing
/// starts, while hashing included, writes nothing.
fn write_unless_modified(
    project: &Project,
    pending: &[&Pending],
    before: &str,
    hash_boundary: impl FnOnce() -> String,
    interrupted: &std::sync::atomic::AtomicBool,
) -> Result<bool> {
    let modified = hash_boundary() != before;
    write_readings(project, if modified { &[] } else { pending }, interrupted)?;
    Ok(modified)
}

fn write_readings(
    project: &Project,
    pending: &[&Pending],
    interrupted: &std::sync::atomic::AtomicBool,
) -> Result<()> {
    if interrupted.load(Ordering::SeqCst) {
        return Err(Error::Interrupted);
    }
    // Each ought's files are its own, so they're written at the same time, on more threads than
    // cores: writing mostly waits, for each history append to reach the disk and, on Windows, for
    // the virus scanner, and more threads keep more of those waits going at once.
    let workers = 4 * crate::drift::cores();
    let written = crate::drift::par_map_on(workers, 2 * 1024 * 1024, pending.len(), |k| {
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
                    outside_tests: r.outside_tests.clone(),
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
    /// The run's shared fixtures; `None` for `oughta drill`.
    fixtures: Option<Arc<SharedFixtures>>,
}

/// Other rigs for `create_context_for_rig`, as of the start of the run (G3). Their state is read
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

/// The environment of a reading (`in_drill` for a drill probe).
fn reading_env(
    ws: &Workspace,
    base: &EnvBase,
    tracker: &Arc<ProcessTracker>,
    others: &Arc<Others>,
    in_drill: bool,
) -> Arc<ReadingEnv> {
    Arc::new(ReadingEnv {
        project_root: ws.project.root.clone(),
        now: base.now.clone(),
        tracker: tracker.clone(),
        minimal_env: base.minimal_env.clone(),
        other_rigs: Some(others.clone() as Arc<dyn OtherRigs>),
        in_drill,
        fixtures: base.fixtures.clone(),
        outside_tests: Mutex::default(),
    })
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
    // A drill probe records nothing, so it needs no ought guard and no state.
    if opts.drill {
        let inv = Invocation {
            ws,
            i,
            env: reading_env(ws, base, tracker, others, true),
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
                    guard: None,
                    cue_timed_out: false,
                };
            }
            // A real reading, under the drill deadline, never running the cue (below).
            DrillOutcome::NoDrillProbe => {}
        }
    }
    let guard = match state::try_take_ought_guard(&ws.project, &name) {
        Ok(Ok(guard)) => guard,
        Ok(Err(since)) => {
            return Done {
                outcome: Outcome::Skipped {
                    previous: state::last_under(&ws.project, &name, &hashes),
                    cue_ms: None,
                    busy_since: Some(since),
                },
                pending: None,
                guard: None,
                cue_timed_out: false,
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
                    outside_tests: Vec::new(),
                },
                pending: None,
                guard: None,
                cue_timed_out: false,
            };
        }
    };
    read_guarded(ws, opts, i, a, base, tracker, others, guard)
}

/// A reading of ought `i` under its ought guard: cue, unless skipped, then probe.
#[allow(clippy::too_many_arguments)]
fn read_guarded(
    ws: &Workspace,
    opts: &Options,
    i: usize,
    a: &Assessment,
    base: &EnvBase,
    tracker: &Arc<ProcessTracker>,
    others: &Arc<Others>,
    guard: state::OughtGuard,
) -> Done {
    let name = ws.spec.oughts[i].name.clone();
    let hashes = a.current.clone().expect("runnable oughts are hashed");
    let previous = state::previous_reading(&ws.project, &name, &hashes);
    let store = Arc::new(Mutex::new(StoreSlot {
        value: state::read_store(&ws.project, &name, &hashes),
        written: false,
    }));
    let read_at = jiff::Timestamp::now();
    let env = reading_env(ws, base, tracker, others, false);
    let inv = Invocation {
        ws,
        i,
        env: env.clone(),
        previous,
        store: store.clone(),
    };
    let mut done = Done {
        outcome: Outcome::Wip,
        pending: None,
        guard: Some(guard),
        cue_timed_out: false,
    };
    let skip_cue = opts.skip_cue || opts.drill;
    // A drill without a drill probe is a real reading under the drill deadline, never running
    // the cue.
    let fallback_limit = opts.drill.then_some(rig::DRILL_TIMEOUT);
    let r = inv.read(skip_cue, fallback_limit);
    let outside_tests = env.outside_tests.lock().unwrap().clone();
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
                outside_tests: outside_tests.clone(),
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
                    outside_tests: outside_tests.clone(),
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
                Failure::Timeout => {
                    done.cue_timed_out = true;
                    Error::CueTimedOut(name.clone()).to_string()
                }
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
    let name = name.to_string();
    match drift {
        Drift::Missing => Error::Missing { name, rig_exists }.to_string(),
        Drift::Wip {
            still_locked: true, ..
        } => Error::WipStillLocked(name).to_string(),
        Drift::Wip { .. } | Drift::Ok => String::new(),
        Drift::Stale { intent, checked } => Error::Stale {
            name,
            intent: *intent,
            checked: *checked,
        }
        .to_string(),
        Drift::Modified => Error::Modified(name).to_string(),
        Drift::Broken(why) => Error::Broken {
            name,
            why: why.clone(),
        }
        .to_string(),
        Drift::Orphan => Error::Orphan(name).to_string(),
    }
}

/// The command to read a STALE or MODIFIED ought anyway, shown under its row. MISSING oughts get
/// theirs once, after the summary (`missing_anyway`).
fn run_anyway(name: &str, drift: &Drift, opts: &Options) -> Option<String> {
    let status = drift.name();
    match drift {
        Drift::Stale { .. } | Drift::Modified => {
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

/// The command to read the MISSING oughts with a rig folder anyway, once for all of them: a new
/// spec has many, and the same lines under each would bury the rest.
fn missing_anyway(rows: &[Row], opts: &Options) -> Option<String> {
    let mut missing = rows.iter().filter(|r| {
        r.drift == Drift::Missing && matches!(r.outcome, Outcome::NotRun { rig_exists: true })
    });
    let first = missing.next()?;
    let (whom, name) = if missing.next().is_none() {
        ("it", first.name.as_str())
    } else {
        ("one", "NAME")
    };
    let skip = if opts.drill { "" } else { " --skip-cue" };
    let command = opts.command();
    // Drilling every new rig at once is the usual next step after writing a spec.
    let all = if opts.drill && whom == "one" {
        ", or all of them: oughta drill --drift MISSING"
    } else {
        ""
    };
    Some(format!(
        "To {command} {whom} anyway: oughta {command} {name}{skip} --drift MISSING{all}"
    ))
}

/// What to do about oughts read with `--drift` that passed, once after the summary: their `PASS`
/// or `DRILL PASS` doesn't count, and the exit code stays 1, until they're locked.
fn pass_with_drift(rows: &[Row], opts: &Options) -> Option<String> {
    let mut passed = rows.iter().filter(|r| {
        r.drift != Drift::Ok
            && match &r.outcome {
                Outcome::Read { kind, .. } => *kind == VerdictKind::Pass,
                Outcome::Drilled { result, .. } => result.as_ref().is_ok_and(|m| m.is_empty()),
                _ => false,
            }
    });
    let first = passed.next()?;
    let (rigs, name) = if passed.next().is_none() {
        ("the rig", first.name.as_str())
    } else {
        ("each rig", "NAME")
    };
    let label = if opts.drill { "DRILL PASS" } else { "PASS" };
    Some(format!(
        "A {label} with drift doesn't count until locked: review {rigs}, then: oughta lock {name}"
    ))
}

/// An ERROR's reason as shown under it: in parentheses when it's one line.
fn error_reason(reason: &str) -> String {
    if reason.contains('\n') {
        reason.to_string()
    } else {
        format!("({reason})")
    }
}

/// The detail human output gives a row, without times, empty for none: a not-run row's
/// drift detail, or the reason of a skipped or busy row's last verdict unless PASS. JSON gives
/// the same text as `detail`.
fn detail(row: &Row) -> String {
    match &row.outcome {
        Outcome::Wip | Outcome::NotRun { .. } | Outcome::NoRig | Outcome::Orphan => {
            row.drift.detail()
        }
        Outcome::Skipped {
            previous: Some(p), ..
        } if p.kind != VerdictKind::Pass => p.reason.clone(),
        _ => String::new(),
    }
}

fn human(out: &mut dyn Write, rows: &[Row], opts: &Options, summary: &str) -> Result<()> {
    let mut lines = Vec::new();
    for row in rows {
        let name = &row.name;
        let mut line = match &row.outcome {
            Outcome::Wip => {
                let mut l = Line::wip(name, 0, &detail(row));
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
                let mut l = Line::drift(row.drift.name(), name, 0, &detail(row));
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
                outside_tests,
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
                if !outside_tests.is_empty() {
                    l.extra.push(rig::outside_tests::advice(outside_tests));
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
                        let reason = detail(row);
                        if !reason.is_empty() {
                            l.extra.push(if p.kind == VerdictKind::Error {
                                error_reason(&reason)
                            } else {
                                reason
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
    for hint in [missing_anyway(rows, opts), pass_with_drift(rows, opts)]
        .into_iter()
        .flatten()
    {
        lines.push(Line::note(&hint));
    }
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
            outside_tests,
        } => {
            set("result", json!("read"));
            set("verdict", json!(kind.name()));
            set("reason", json!(reason));
            set("cue_ms", json!(cue_ms));
            set("probe_ms", json!(probe_ms));
            set("output", json!(printed));
            set("outside_tests", json!(outside_tests));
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
                        "mismatches",
                        json!(
                            mm.iter()
                                .map(|m| json!({
                                    "case": m.case,
                                    "expected": m.expected.name(),
                                    "expected_reason_contains": m.expected_reason_contains,
                                    "got": m.got.name(),
                                    "reason": m.reason,
                                }))
                                .collect::<Vec<_>>()
                        ),
                    );
                }
                Err(e) => set("reason", json!(e)),
            }
        }
    }
    let detail = detail(r);
    if !detail.is_empty() {
        set("detail", json!(detail));
    }
    v
}

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/interrupt_before_writing_writes_nothing/unit.rs"]
mod interrupt_before_writing_writes_nothing;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/probe_times_in_tenths_of_seconds/unit.rs"]
mod probe_times_in_tenths_of_seconds;
