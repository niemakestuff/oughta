//! `oughta lock`: make the lock match the spec and rigs (sections 5, 6, 7.0.1).

use std::collections::{BTreeSet, HashMap};
use std::io::Write;
use std::sync::Arc;

use crate::drift::{Drift, Workspace};
use crate::error::{Error, Result};
use crate::hash::normalize;
use crate::lock::Lock;
use crate::project::Project;

#[derive(Default)]
struct Summary {
    added: Vec<usize>,
    changed: Vec<usize>,
    deactivated: Vec<usize>,
    removed: Vec<String>,
    /// Removed name, added ought: a removed entry and an added ought with the same intent and
    /// `checked`.
    renamed: Vec<(String, usize)>,
    rig_changed_only: Vec<usize>,
    intent_changed_rig_same: Vec<usize>,
    /// The lock was from an older oughta: every ought was locked anew, which changes no
    /// requirement.
    upgraded: bool,
}

pub fn lock(project: Project, targets: &[String], out: &mut dyn Write) -> Result<u8> {
    project.refuse_if_nested("lock")?;
    // From here on, Ctrl-C is an interrupt (G8).
    let tracker = crate::runner::tracker();
    let _run_guard = crate::state::take_run_guard_exclusive(&project)?;
    // Loaded under the run guard: loaded before, the lock could be from before another
    // `oughta lock` wrote it, and writing it back would undo that one.
    let (ws, older) = Workspace::load_for_lock(project)?;
    let shared = Arc::new(ws);
    let ws = &*shared;
    let before = crate::hash::boundary(&ws.project.root, &ws.ignores);
    let selected = ws.spec.resolve(targets)?;
    let assessments = ws.assess_with_loaded(&selected);
    // Drill cases see no state of other rigs.
    let others = Arc::new(crate::runner::Others::new(shared.clone(), false));
    others.assessed(&assessments);
    let env = Arc::new(crate::rig::context::ReadingEnv {
        project_root: ws.project.root.clone(),
        now: crate::rig::context::TimeData::local(jiff::Timestamp::now()),
        tracker: tracker.clone(),
        minimal_env: crate::command::minimal_environment(),
        other_rigs: Some(others.clone()),
        in_drill: true,
        // The drill gate runs no shared fixture.
        fixtures: None,
        outside_tests: std::sync::Mutex::default(),
    });
    let selected = loaded_first(ws, &selected, &assessments);
    let gates = drill_gates(ws, &selected, &assessments, &env, &others);
    let mut new_lock = Lock {
        format_version: crate::lock::VERSION,
        oughts: ws.lock.oughts.clone(),
    };
    let mut summary = Summary {
        upgraded: older.is_some(),
        ..Summary::default()
    };
    let mut lines = Vec::new();
    // Oughts the targets select and already locked as they are, with their notes: after the other
    // lines.
    let mut already = Vec::new();
    if let Some(version) = older {
        lines.push(format!(
            "! the lock had format version {version}, from an older oughta: its entries were ignored, and every ought is locked anew"
        ));
    }
    let mut refused = false;
    let mut without_rig = Vec::new();

    for &i in &selected {
        let ought = &ws.spec.oughts[i];
        let name = &ought.name;
        let a = &assessments[&i];
        match &a.drift {
            Drift::Wip { .. } => {
                if new_lock.oughts.remove(name).is_some() {
                    summary.deactivated.push(i);
                    lines.push(format!("- unlocked: {name} (WIP)"));
                }
                continue;
            }
            Drift::Broken(why) => {
                refused = true;
                // Locked with no rig folder: renamed, maybe, as a MISSING ought with none.
                if !a.rig_exists {
                    without_rig.push(name.clone());
                }
                lines.push(format!("✗ not locked: {name} — BROKEN: {why}"));
                continue;
            }
            Drift::Missing if !a.rig_exists => {
                refused = true;
                without_rig.push(name.clone());
                lines.push(format!(
                    "✗ not locked: {name} — no rig yet: build .oughta/rigs/{name}/rig.star"
                ));
                continue;
            }
            _ => {}
        }
        if let Some(Err(why)) = gates.get(&i) {
            refused = true;
            lines.push(format!("✗ not locked: {name} — {why}"));
            lines.extend(unread_docs(ws, i, &a.loaded));
            continue;
        }
        let current = a.current.clone().expect("hashed");
        match ws.lock.oughts.get(name) {
            None => summary.added.push(i),
            Some(old) => {
                let prose_changed = old.intent_hash != current.intent_hash
                    || old.checked_hash != current.checked_hash;
                let rig_changed = old.rig_hash != current.rig_hash;
                if prose_changed {
                    summary.changed.push(i);
                    if !rig_changed {
                        summary.intent_changed_rig_same.push(i);
                    }
                } else if rig_changed {
                    summary.rig_changed_only.push(i);
                }
            }
        }
        if ws.lock.oughts.get(name) != Some(&current) {
            lines.push(format!("✓ locked: {name}"));
            // Locking is when to hear that its probe ran tests whose weakening won't show.
            if let Some(last) = crate::state::last_under(&ws.project, name, &current)
                && !last.outside_tests.is_empty()
            {
                lines.push(format!(
                    "  {}",
                    crate::rig::outside_tests::advice(&last.outside_tests)
                ));
            }
            lines.extend(unread_docs(ws, i, &a.loaded));
        } else if !targets.is_empty() {
            // Selected by a target, its notes still apply, though nothing changes.
            let notes = unread_docs(ws, i, &a.loaded);
            if !notes.is_empty() {
                already.push(format!("= already locked: {name}"));
                already.extend(notes);
            }
        }
        new_lock.oughts.insert(name.clone(), current);
    }

    tracker.kill_all();
    let hash = || crate::hash::boundary(&ws.project.root, &ws.ignores);
    if !unchanged(hash, &before, &crate::rig::INTERRUPTED)? {
        writeln!(
            out,
            "✗ not locked: the spec, the lock or a rig changed while drill cases ran (a drill probe must only look). Nothing was locked"
        )
        .map_err(|e| Error::io("<stdout>", e))?;
        return Ok(1);
    }
    // The orphans' lock entries, removed.
    let mut removed_entries = Vec::new();
    if targets.is_empty() {
        let orphans = ws.orphans();
        // With no oughts/, every rig folder is an orphan: deleting them would lose all history.
        let no_spec = !ws.project.oughts_dir().exists();
        let keep_folders = !without_rig.is_empty();
        for name in &orphans {
            if let Some(entry) = new_lock.oughts.remove(name) {
                summary.removed.push(name.clone());
                removed_entries.push((name.clone(), entry));
            }
            let dir = ws.project.rig_dir(name);
            if ws.has_rig_folder(name) {
                if no_spec {
                    lines.push(format!(
                        "! kept orphan rig folder .oughta/rigs/{name}/: oughts/ doesn't exist; restore it, or create it empty to delete the folder"
                    ));
                } else if keep_folders {
                    lines.push(format!(
                        "! kept orphan rig folder .oughta/rigs/{name}/: did you rename {name} to {}? rename the rig folder",
                        without_rig.join(" or ")
                    ));
                } else {
                    std::fs::remove_dir_all(&dir).map_err(|e| Error::io(&dir, e))?;
                    lines.push(format!("- removed orphan rig folder .oughta/rigs/{name}/"));
                }
            }
        }
    }

    pair_renames(ws, &mut summary, &removed_entries, &new_lock);

    let path = ws.project.lock_file();
    let old_text = std::fs::read_to_string(&path).unwrap_or_default();
    if new_lock.render() != old_text {
        new_lock.write(&path)?;
    }

    // Oughts were handled loaded rigs first; the summary lists them in spec order.
    for list in [
        &mut summary.added,
        &mut summary.changed,
        &mut summary.deactivated,
        &mut summary.rig_changed_only,
        &mut summary.intent_changed_rig_same,
    ] {
        list.sort_unstable();
    }
    summary.renamed.sort_unstable_by_key(|&(_, i)| i);
    let mut text = String::new();
    // A line can hold a rig's text: a drill case's reason, a `fail()` message.
    for l in &lines {
        text.push_str(&crate::report::printable(l));
        text.push('\n');
    }
    // Removing a lock entry with no rig folder prints no line, but it isn't nothing.
    if lines.is_empty() && summary.removed.is_empty() {
        text.push_str("Nothing to lock: the lock already matches.\n");
    }
    for l in &already {
        text.push_str(&crate::report::printable(l));
        text.push('\n');
    }
    if !text.is_empty() {
        text.push('\n');
    }
    // The summary holds the spec's text: intents and `checked` texts.
    text.push_str(&crate::report::printable(&render_summary(ws, &summary)));
    out.write_all(text.as_bytes())
        .map_err(|e| Error::io("<stdout>", e))?;
    Ok(u8::from(refused))
}

/// The notes for the project docs ought `i`'s intent names that its rig, with the rigs it loads
/// (`loaded`), never reads, each indented under the ought's line.
fn unread_docs(ws: &Workspace, i: usize, loaded: &BTreeSet<String>) -> Vec<String> {
    let ought = &ws.spec.oughts[i];
    let sources = || {
        let mut rigs = loaded.clone();
        rigs.insert(ought.name.clone());
        crate::named_docs::rig_sources(&ws.project, &ws.ignores, &rigs)
    };
    crate::named_docs::unread(&ws.project.root, &ought.intent, sources)
        .iter()
        .map(|path| format!("  {}", crate::named_docs::advice(path)))
        .collect()
}

/// Whether `hash` gives the boundary's hash from `before` the drill cases. The interrupt is
/// checked after hashing, so an interrupt while the boundary is hashed writes nothing either (G8).
fn unchanged(
    hash: impl FnOnce() -> String,
    before: &str,
    interrupted: &std::sync::atomic::AtomicBool,
) -> Result<bool> {
    let after = hash();
    if interrupted.load(std::sync::atomic::Ordering::SeqCst) {
        return Err(Error::Interrupted);
    }
    Ok(after == before)
}

/// The selected oughts in spec order, except that a rig another selected rig loads comes
/// before it, so a meta-ought's drill cases can use the rig locked just before.
/// `selected` reordered so each ought comes after the oughts its rig loads, otherwise in spec
/// order: each time, the first ought in spec order whose loaded rigs are all placed.
fn loaded_first(
    ws: &Workspace,
    selected: &[usize],
    assessments: &HashMap<usize, crate::drift::Assessment>,
) -> Vec<usize> {
    let position: HashMap<&str, usize> = selected
        .iter()
        .enumerate()
        .map(|(p, &i)| (ws.spec.oughts[i].name.as_str(), p))
        .collect();
    let mut waiting_on = vec![0usize; selected.len()];
    let mut dependents = vec![Vec::new(); selected.len()];
    for (p, &i) in selected.iter().enumerate() {
        for name in &assessments[&i].loaded {
            if let Some(&d) = position.get(name.as_str())
                && d != p
            {
                waiting_on[p] += 1;
                dependents[d].push(p);
            }
        }
    }
    let mut ready: BTreeSet<usize> = (0..selected.len())
        .filter(|&p| waiting_on[p] == 0)
        .collect();
    let mut unplaced: BTreeSet<usize> = (0..selected.len()).collect();
    let mut order = Vec::with_capacity(selected.len());
    // Load loops make oughts BROKEN, so something is always ready; but never loop forever.
    while let Some(p) = ready.pop_first().or_else(|| unplaced.first().copied()) {
        ready.remove(&p);
        unplaced.remove(&p);
        order.push(selected[p]);
        for &q in &dependents[p] {
            waiting_on[q] -= 1;
            if waiting_on[q] == 0 && unplaced.contains(&q) {
                ready.insert(q);
            }
        }
    }
    order
}

/// The drill gate of every selected ought that can be locked, on all cores: one wave after
/// another, each ought in the wave after the oughts its rig loads, which count as locked (`OK`)
/// once they pass, so their drill cases can use them. A rig can also reach an ought by name
/// alone (`create_context_for_rig`), so a failed gate is tried once more afterwards, one at a time
/// in order, with every ought that passed counting as locked.
fn drill_gates(
    ws: &Workspace,
    order: &[usize],
    assessments: &HashMap<usize, crate::drift::Assessment>,
    env: &Arc<crate::rig::context::ReadingEnv>,
    others: &crate::runner::Others,
) -> HashMap<usize, std::result::Result<(), String>> {
    let lockable = |i: usize| {
        let a = &assessments[&i];
        match &a.drift {
            Drift::Wip { .. } | Drift::Broken(_) => false,
            Drift::Missing => a.rig_exists,
            _ => true,
        }
    };
    // An ought's wave is one after the latest wave of the oughts it loads.
    let mut wave_of: HashMap<&str, usize> = HashMap::new();
    let mut waves: Vec<Vec<usize>> = Vec::new();
    for &i in order.iter().filter(|&&i| lockable(i)) {
        let name = ws.spec.oughts[i].name.as_str();
        let wave = assessments[&i]
            .loaded
            .iter()
            .filter(|n| n.as_str() != name)
            .filter_map(|n| wave_of.get(n.as_str()))
            .map(|w| w + 1)
            .max()
            .unwrap_or(0);
        wave_of.insert(name, wave);
        if waves.len() <= wave {
            waves.resize(wave + 1, Vec::new());
        }
        waves[wave].push(i);
    }
    let mut gates = HashMap::new();
    for wave in waves {
        let results = crate::drift::par_map(wave.len(), |k| crate::drill::gate(ws, wave[k], env));
        for (i, result) in wave.into_iter().zip(results) {
            if result.is_ok() {
                let current = assessments[&i].current.as_ref().expect("hashed");
                others.locked(&ws.spec.oughts[i].name, current);
            }
            gates.insert(i, result);
        }
    }
    for &i in order {
        if matches!(gates.get(&i), Some(Err(_))) {
            let result = crate::drill::gate(ws, i, env);
            if result.is_ok() {
                let current = assessments[&i].current.as_ref().expect("hashed");
                others.locked(&ws.spec.oughts[i].name, current);
            }
            gates.insert(i, result);
        }
    }
    gates
}

/// Moves each removed entry and added ought with the same intent and `checked` to `renamed`:
/// a rename of the key and the rig folder together. When several removed entries or added oughts
/// share them, none is paired, since which went where can't be told.
fn pair_renames(
    ws: &Workspace,
    summary: &mut Summary,
    removed: &[(String, crate::lock::LockEntry)],
    new_lock: &Lock,
) {
    type Key<'a> = (&'a str, &'a str);
    let mut removed_by: HashMap<Key, Vec<&str>> = HashMap::new();
    for (name, entry) in removed {
        removed_by
            .entry((&entry.intent_hash, &entry.checked_hash))
            .or_default()
            .push(name);
    }
    let mut added_by: HashMap<Key, Vec<usize>> = HashMap::new();
    for &i in &summary.added {
        let entry = &new_lock.oughts[&ws.spec.oughts[i].name];
        added_by
            .entry((&entry.intent_hash, &entry.checked_hash))
            .or_default()
            .push(i);
    }
    let mut renamed = Vec::new();
    for (key, added) in &added_by {
        if let ([i], Some([old])) = (added.as_slice(), removed_by.get(key).map(Vec::as_slice)) {
            renamed.push(((*old).to_string(), *i));
        }
    }
    summary
        .added
        .retain(|i| !renamed.iter().any(|(_, new)| new == i));
    summary
        .removed
        .retain(|name| !renamed.iter().any(|(old, _)| old == name));
    summary.renamed = renamed;
}

fn describe(ws: &Workspace, i: usize) -> String {
    let o = &ws.spec.oughts[i];
    let checked = o
        .checked
        .as_ref()
        .map(|w| normalize(w.text()))
        .unwrap_or_default();
    format!(
        "    {}: {} (checked: {checked})\n",
        o.name,
        normalize(&o.intent)
    )
}

fn names(ws: &Workspace, list: &[usize]) -> String {
    let names: Vec<&str> = list
        .iter()
        .map(|&i| ws.spec.oughts[i].name.as_str())
        .collect();
    names.join(", ")
}

fn render_summary(ws: &Workspace, s: &Summary) -> String {
    if s.upgraded {
        return "No requirement changes to relay: every ought was locked anew after the upgrade (`oughta help upgrade`).\n".into();
    }
    let relayed = !(s.added.is_empty()
        && s.changed.is_empty()
        && s.deactivated.is_empty()
        && s.renamed.is_empty()
        && s.removed.is_empty());
    if !relayed && s.rig_changed_only.is_empty() {
        return "No requirement changes.\n".into();
    }
    let mut t = String::new();
    if relayed {
        t.push_str("Requirement changes to relay to the human, in plain words:\n");
        for (title, list) in [
            ("Added", &s.added),
            ("Changed", &s.changed),
            (
                "Deactivated (marked WIP, no longer checked)",
                &s.deactivated,
            ),
        ] {
            if !list.is_empty() {
                t.push_str(&format!("  {title}:\n"));
                for &i in list {
                    t.push_str(&describe(ws, i));
                }
            }
        }
        if !s.renamed.is_empty() {
            t.push_str("  Renamed:\n");
            for (old, i) in &s.renamed {
                t.push_str(&format!("    {old} to {}\n", ws.spec.oughts[*i].name));
            }
        }
        if !s.removed.is_empty() {
            t.push_str("  Removed:\n");
            for name in &s.removed {
                t.push_str(&format!("    {name}\n"));
            }
        }
    }
    if !s.rig_changed_only.is_empty() {
        if t.is_empty() {
            t.push_str("No requirement changes to relay to the human.\n");
        }
        t.push_str(&format!(
            "Rig changed, intent unchanged: {}. Check that each rig still checks its whole intent.\n",
            names(ws, &s.rig_changed_only)
        ));
    }
    if !s.intent_changed_rig_same.is_empty() {
        t.push_str(&format!(
            "Intent or checked changed, rig unchanged: {}\n",
            names(ws, &s.intent_changed_rig_same)
        ));
    }
    t
}

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/e0703_lock_interrupted_writes_nothing/unit.rs"]
mod e0703_lock_interrupted_writes_nothing;
