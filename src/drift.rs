//! Drift: how the lock compares to the spec and the rigs.

use std::collections::{BTreeSet, HashMap};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

use crate::error::{Error, Result};
use crate::hash::{self, FileHasher, Ignores};
use crate::lock::{Lock, LockEntry};
use crate::project::Project;
use crate::spec::Spec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Drift {
    Ok,
    Wip {
        via: Option<String>,
        still_locked: bool,
    },
    Missing,
    Stale {
        intent: bool,
        checked: bool,
    },
    Modified,
    Broken(String),
    Orphan,
}

impl Drift {
    pub fn name(&self) -> &'static str {
        match self {
            Drift::Ok => "OK",
            Drift::Wip { .. } => "WIP",
            Drift::Missing => "MISSING",
            Drift::Stale { .. } => "STALE",
            Drift::Modified => "MODIFIED",
            Drift::Broken(_) => "BROKEN",
            Drift::Orphan => "ORPHAN",
        }
    }

    /// What `status` says next to the drift.
    pub fn detail(&self) -> String {
        match self {
            Drift::Ok => String::new(),
            Drift::Wip {
                via,
                still_locked: true,
            } => {
                let via = via
                    .as_ref()
                    .map(|v| format!("via {v}; "))
                    .unwrap_or_default();
                format!("({via}still locked: run oughta lock)")
            }
            Drift::Wip {
                via: Some(v),
                still_locked: false,
            } => format!("(via {v})"),
            Drift::Wip { .. } => String::new(),
            Drift::Missing => "not locked yet".into(),
            Drift::Stale { intent, checked } => {
                format!("{} since lock", stale_what(*intent, *checked))
            }
            Drift::Modified => "rig changed since lock".into(),
            Drift::Broken(why) => why.clone(),
            Drift::Orphan => "not a concrete ought in the spec".into(),
        }
    }
}

pub fn stale_what(intent: bool, checked: bool) -> &'static str {
    match (intent, checked) {
        (true, true) => "intent and checked changed",
        (true, false) => "intent changed",
        _ => "checked changed",
    }
}

/// The drift of one concrete ought, with the hashes computed from the spec and disk now.
#[derive(Debug, Clone)]
pub struct Assessment {
    pub drift: Drift,
    /// `None` when the rig couldn't be hashed (no rig folder, WIP, or BROKEN).
    pub current: Option<LockEntry>,
    pub rig_exists: bool,
    /// The rigs its rig loads, itself included; empty when it couldn't be hashed.
    pub loaded: BTreeSet<String>,
}

/// A loaded project: spec, lock and what's needed to hash rigs.
pub struct Workspace {
    pub project: Project,
    pub spec: Spec,
    pub lock: Lock,
    pub ignores: Ignores,
    shared: OnceLock<std::result::Result<FileHasher, String>>,
    folder_names: OnceLock<Vec<String>>,
    rig_folders: OnceLock<Vec<String>>,
}

impl Workspace {
    pub fn load(project: Project) -> Result<Workspace> {
        let spec = Spec::load(&project.root)?;
        let lock = Lock::read(&project.lock_file())?;
        crate::audit::validate_all(&project)?;
        Ok(Workspace::new(project, spec, lock))
    }

    /// For `oughta lock`: a lock from an older oughta is read as an empty one, so every ought is
    /// locked anew. Also returns that lock's version.
    pub fn load_for_lock(project: Project) -> Result<(Workspace, Option<u64>)> {
        let spec = Spec::load(&project.root)?;
        let (lock, older) = match Lock::read(&project.lock_file()) {
            Err(Error::LockOlder { found, .. }) => (Lock::default(), Some(found)),
            lock => (lock?, None),
        };
        crate::audit::validate_all(&project)?;
        Ok((Workspace::new(project, spec, lock), older))
    }

    pub fn new(project: Project, spec: Spec, lock: Lock) -> Workspace {
        let ignores = Ignores::new(&project.root);
        Workspace {
            project,
            spec,
            lock,
            ignores,
            shared: OnceLock::new(),
            folder_names: OnceLock::new(),
            rig_folders: OnceLock::new(),
        }
    }

    /// The hasher state after `.oughta/shared/`, computed once per invocation and cloned for
    /// each rig: `shared/` comes first in the hash input, so this gives the same `rig_hash` as
    /// hashing everything per rig, and a large `shared/` costs nothing extra per rig.
    fn shared_hasher(&self) -> std::result::Result<FileHasher, String> {
        self.shared
            .get_or_init(|| {
                let mut hasher = FileHasher::default();
                self.hash_folder(&mut hasher, &self.project.shared_dir())?;
                Ok(hasher)
            })
            .clone()
    }

    /// Adds the hashed files of `dir`, under `.oughta/`, to `hasher`.
    fn hash_folder(
        &self,
        hasher: &mut FileHasher,
        dir: &std::path::Path,
    ) -> std::result::Result<(), String> {
        let files = hash::list_files(dir, &self.project.dot_dir(), &self.ignores)
            .map_err(|p| symlink_message(&p, &self.project))?;
        for f in &files {
            hasher
                .add(f)
                .map_err(|e| format!("can't read {}: {e}", f.rel))?;
        }
        Ok(())
    }

    /// `rig_hash`: `shared/`, then the rig folder, then each loaded rig's folder (by name).
    pub fn rig_hash(
        &self,
        name: &str,
        loaded: &BTreeSet<String>,
    ) -> std::result::Result<String, String> {
        let mut hasher = self.shared_hasher()?;
        let others = loaded.iter().filter(|n| n.as_str() != name);
        for folder in std::iter::once(name).chain(others.map(String::as_str)) {
            self.hash_folder(&mut hasher, &self.project.rig_dir(folder))?;
        }
        Ok(hasher.finish())
    }

    /// The names of the folders in `.oughta/rigs/`, read once per invocation, rig folders or not.
    fn folder_names(&self) -> &[String] {
        self.folder_names.get_or_init(|| {
            let Ok(entries) = std::fs::read_dir(self.project.rigs_dir()) else {
                return Vec::new();
            };
            entries
                .flatten()
                .filter(|e| match e.file_type() {
                    Ok(t) if t.is_symlink() => e.path().is_dir(),
                    Ok(t) => t.is_dir(),
                    Err(_) => false,
                })
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
    }

    /// Whether the folder `.oughta/rigs/NAME/` holds a hashed file or a `rig.star`, which makes
    /// its ought BROKEN if a `.gitignore` matches it. One holding only other ignored files, such
    /// as the `state/` git leaves after a pull deletes or renames an ought, or nothing, isn't a
    /// rig folder, as on a fresh clone.
    fn holds_files(&self, name: &str) -> bool {
        let dir = self.project.rig_dir(name);
        hash::holds_files(&dir, &self.ignores) || dir.join("rig.star").is_file()
    }

    /// The rig folders in `.oughta/rigs/`, by name, read once per invocation on all cores: only
    /// listing every one (orphans) needs them all.
    fn rig_folders(&self) -> &[String] {
        self.rig_folders.get_or_init(|| {
            let names = self.folder_names();
            let holds = par_map(names.len(), |i| self.holds_files(&names[i]));
            names
                .iter()
                .zip(holds)
                .filter(|(_, holds)| *holds)
                .map(|(name, _)| name.clone())
                .collect()
        })
    }

    /// Whether `.oughta/rigs/NAME/` is a rig folder, named exactly so.
    pub fn has_rig_folder(&self, name: &str) -> bool {
        match self.rig_folders.get() {
            Some(folders) => folders.iter().any(|f| f == name),
            None => self.folder_names().iter().any(|f| f == name) && self.holds_files(name),
        }
    }

    /// The rig folder of `name` as named on disk, when that's only in another letter case: the
    /// same folder on Windows and macOS, another one on Linux.
    fn miscased_rig_folder(&self, name: &str) -> Option<&str> {
        if self.has_rig_folder(name) {
            return None;
        }
        self.folder_names()
            .iter()
            .filter(|f| f.as_str() != name && f.eq_ignore_ascii_case(name))
            .find(|f| self.has_rig_folder(f))
            .map(String::as_str)
    }

    /// Drift of concrete ought `i`, first match by precedence
    /// WIP > BROKEN > MISSING > STALE > MODIFIED.
    pub fn assess(&self, i: usize) -> Assessment {
        let ought = &self.spec.oughts[i];
        let locked = self.lock.oughts.get(&ought.name);
        let miscased = self.miscased_rig_folder(&ought.name);
        let rig_exists = miscased.is_some() || self.has_rig_folder(&ought.name);
        if let Some(via) = ought.wip_via {
            return Assessment {
                drift: Drift::Wip {
                    via: (via != i).then(|| self.spec.oughts[via].name.clone()),
                    still_locked: locked.is_some(),
                },
                current: None,
                rig_exists,
                loaded: BTreeSet::new(),
            };
        }
        let broken = |why: String| Assessment {
            drift: Drift::Broken(why),
            current: None,
            rig_exists,
            loaded: BTreeSet::new(),
        };
        if let Some(folder) = miscased {
            return broken(format!(
                "its rig folder is .oughta/rigs/{folder}/: rename it to .oughta/rigs/{}/",
                ought.name
            ));
        }
        if !rig_exists {
            if locked.is_some() {
                return broken(format!(
                    "it's locked, but its rig folder .oughta/rigs/{}/ is missing",
                    ought.name
                ));
            }
            return Assessment {
                drift: Drift::Missing,
                current: None,
                rig_exists,
                loaded: BTreeSet::new(),
            };
        }
        let loaded = match crate::rig::check(self, i) {
            Ok(loaded) => loaded,
            Err(why) => return broken(why),
        };
        let rig_hash = match self.rig_hash(&ought.name, &loaded) {
            Ok(h) => h,
            Err(why) => return broken(why),
        };
        let (intent_hash, checked_hash) = self.spec.prose_hashes(i);
        let current = LockEntry {
            intent_hash,
            checked_hash,
            rig_hash,
        };
        let drift = match locked {
            None => Drift::Missing,
            Some(l)
                if l.intent_hash != current.intent_hash
                    || l.checked_hash != current.checked_hash =>
            {
                Drift::Stale {
                    intent: l.intent_hash != current.intent_hash,
                    checked: l.checked_hash != current.checked_hash,
                }
            }
            Some(l) if l.rig_hash != current.rig_hash => Drift::Modified,
            Some(_) => Drift::Ok,
        };
        Assessment {
            drift,
            current: Some(current),
            rig_exists,
            loaded,
        }
    }

    /// The drift of the concrete oughts `selected`, by index, worked out on all cores.
    pub fn assess_some(&self, selected: &[usize]) -> HashMap<usize, Assessment> {
        let found = par_map(selected.len(), |k| self.assess(selected[k]));
        selected.iter().copied().zip(found).collect()
    }

    /// `assess_some`, plus the concrete oughts that their rigs load.
    pub fn assess_with_loaded(&self, selected: &[usize]) -> HashMap<usize, Assessment> {
        let mut found = self.assess_some(selected);
        let loaded: BTreeSet<usize> = found
            .values()
            .flat_map(|a| &a.loaded)
            .filter_map(|n| self.spec.index_of(n))
            .filter(|i| !found.contains_key(i) && self.spec.oughts[*i].is_concrete())
            .collect();
        found.extend(self.assess_some(&loaded.into_iter().collect::<Vec<_>>()));
        found
    }

    /// Lock entries and rig folders whose name isn't a concrete ought, sorted.
    pub fn orphans(&self) -> Vec<String> {
        let concrete = |n: &str| self.spec.get(n).is_some_and(|o| o.is_concrete());
        let mut names: BTreeSet<String> = self
            .lock
            .oughts
            .keys()
            .filter(|n| !concrete(n))
            .cloned()
            .collect();
        for folder in self.rig_folders() {
            // A concrete ought's folder in another letter case makes that ought BROKEN instead.
            let lower = folder.to_ascii_lowercase();
            let miscased = concrete(&lower) && self.miscased_rig_folder(&lower) == Some(folder);
            if !concrete(folder) && !miscased {
                names.insert(folder.clone());
            }
        }
        names.into_iter().collect()
    }
}

/// `f(0)`, `f(1)`, … `f(n - 1)` worked out on all cores, in that order. The threads get
/// oughta's stack size: they load rigs.
pub fn par_map<T: Send>(n: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    par_map_on(cores(), crate::STACK_SIZE, n, f)
}

/// The number of cores.
pub fn cores() -> usize {
    std::thread::available_parallelism().map_or(1, |c| c.get())
}

/// [`par_map`] on `workers` threads with stacks of `stack` bytes (see [`on_threads`]).
pub fn par_map_on<T: Send>(
    workers: usize,
    stack: usize,
    n: usize,
    f: impl Fn(usize) -> T + Sync,
) -> Vec<T> {
    let workers = workers.min(n);
    if workers <= 1 {
        return (0..n).map(f).collect();
    }
    let next = AtomicUsize::new(0);
    let results: Vec<Mutex<Option<T>>> = (0..n).map(|_| Mutex::new(None)).collect();
    on_threads(workers, stack, || {
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            if i >= n {
                break;
            }
            let value = f(i);
            *results[i].lock().unwrap() = Some(value);
        }
    });
    results
        .into_iter()
        .map(|r| r.into_inner().unwrap().expect("worked out"))
        .collect()
}

/// Runs `work` on the calling thread and, at the same time, on `workers - 1` more threads with
/// stacks of `stack` bytes, and returns when every run of it has. Threads the system refuses to
/// start are done without: `work` then runs on those that did start, or on the calling thread
/// alone, so it must take its jobs from a shared queue until none is left.
pub fn on_threads(workers: usize, stack: usize, work: impl Fn() + Sync) {
    std::thread::scope(|scope| {
        for _ in 1..workers {
            let started = std::thread::Builder::new()
                .stack_size(stack)
                .spawn_scoped(scope, &work);
            if started.is_err() {
                break;
            }
        }
        work();
    });
}

/// Starts `work` on a thread with a stack of `stack` bytes or, if the system refuses to start
/// one, runs it on the calling thread before returning (`None`).
pub fn start_or_run_here(
    stack: usize,
    work: impl FnOnce() + Send + 'static,
) -> Option<std::thread::JoinHandle<()>> {
    let work = std::sync::Arc::new(Mutex::new(Some(work)));
    let theirs = work.clone();
    let started = std::thread::Builder::new()
        .stack_size(stack)
        .spawn(move || {
            let work = theirs.lock().unwrap().take();
            if let Some(work) = work {
                work();
            }
        });
    match started {
        Ok(thread) => Some(thread),
        Err(_) => {
            let work = work.lock().unwrap().take();
            if let Some(work) = work {
                work();
            }
            None
        }
    }
}

fn symlink_message(path: &std::path::Path, project: &Project) -> String {
    format!(
        "{} is a symlink; symlinks can't be hashed the same on every OS. Replace it with a real file",
        crate::project::slash_relative(path, &project.root)
    )
}

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/g14_damaged_or_older_lock_refused/unit.rs"]
mod g14_damaged_or_older_lock_refused;
