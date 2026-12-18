//! `oughta lock`: make the lock match the spec and rigs (sections 5, 6, 7.0.1).

use std::collections::HashMap;
use std::io::Write;
use std::sync::Arc;

use crate::drift::{Drift, Workspace};
use crate::error::{Error, Result};
use crate::hash::normalize;
use crate::lock::Lock;

#[derive(Default)]
struct Summary {
    added: Vec<usize>,
    changed: Vec<usize>,
    deactivated: Vec<usize>,
    removed: Vec<String>,
    rig_changed_only: Vec<usize>,
    intent_changed_rig_same: Vec<usize>,
}

pub fn lock(ws: &Workspace, targets: &[String], out: &mut dyn Write) -> Result<u8> {
    let _project_lock = crate::state::lock_project_exclusive(&ws.project)?;
    let before = crate::hash::boundary(&ws.project.root, &ws.ignores);
    let assessments: HashMap<usize, crate::drift::Assessment> = ws
        .spec
        .concrete()
        .into_iter()
        .map(|i| (i, ws.assess(i)))
        .collect();
    let tracker = crate::runner::tracker();
    let others = Arc::new(crate::runner::Others::new(ws, &assessments));
    let env = Arc::new(crate::rig::context::ReadingEnv {
        project_root: ws.project.root.clone(),
        now: crate::rig::context::TimeData::local(jiff::Timestamp::now()),
        tracker: tracker.clone(),
        minimal_env: crate::command::minimal_environment(&ws.project.root),
        other_rigs: Some(others.clone()),
        in_drill: true,
    });
    let selected = loaded_first(ws, &ws.spec.resolve(targets)?, &assessments);
    let mut new_lock = Lock {
        version: crate::lock::VERSION,
        oughts: ws.lock.oughts.clone(),
    };
    let mut summary = Summary::default();
    let mut lines = Vec::new();
    let mut refused = false;
    let mut missing_without_rig = Vec::new();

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
                lines.push(format!("✗ not locked: {name} — BROKEN: {why}"));
                continue;
            }
            Drift::Missing if !a.rig_exists => {
                refused = true;
                missing_without_rig.push(name.clone());
                lines.push(format!(
                    "✗ not locked: {name} — no rig yet: build .oughta/rigs/{name}/rig.star"
                ));
                continue;
            }
            _ => {}
        }
        if let Err(why) = crate::drill::gate(ws, i, &env) {
            refused = true;
            lines.push(format!("✗ not locked: {name} — {why}"));
            continue;
        }
        let current = a.current.clone().expect("hashed");
        match ws.lock.oughts.get(name) {
            None => summary.added.push(i),
            Some(old) => {
                let prose_changed =
                    old.intent_hash != current.intent_hash || old.when_hash != current.when_hash;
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
        }
        others.locked(ws, name, &current);
        new_lock.oughts.insert(name.clone(), current);
    }

    tracker.kill_all();
    if crate::rig::INTERRUPTED.load(std::sync::atomic::Ordering::SeqCst) {
        return Err(Error::Interrupted);
    }
    if crate::hash::boundary(&ws.project.root, &ws.ignores) != before {
        writeln!(
            out,
            "✗ not locked: the spec, the lock or a rig changed while drill cases ran (a drill probe must only look). Nothing was locked"
        )
        .map_err(|e| Error::io("<stdout>", e))?;
        return Ok(1);
    }
    if targets.is_empty() {
        let orphans = ws.orphans();
        let keep_folders = !missing_without_rig.is_empty();
        for name in &orphans {
            if new_lock.oughts.remove(name).is_some() {
                summary.removed.push(name.clone());
            }
            let dir = ws.project.rig_dir(name);
            if dir.is_dir() {
                if keep_folders {
                    lines.push(format!(
                        "! kept orphan rig folder .oughta/rigs/{name}/: did you rename {name} to {}? rename the rig folder",
                        missing_without_rig.join(" or ")
                    ));
                } else {
                    std::fs::remove_dir_all(&dir).map_err(|e| Error::io(&dir, e))?;
                    lines.push(format!("- removed orphan rig folder .oughta/rigs/{name}/"));
                }
            }
        }
    }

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
    let mut text = String::new();
    for l in &lines {
        text.push_str(l);
        text.push('\n');
    }
    // Removing a lock entry with no rig folder prints no line, but it isn't nothing.
    if lines.is_empty() && summary.removed.is_empty() {
        text.push_str("Nothing to lock: the lock already matches.\n");
    }
    if !text.is_empty() {
        text.push('\n');
    }
    text.push_str(&render_summary(ws, &summary));
    out.write_all(text.as_bytes())
        .map_err(|e| Error::io("<stdout>", e))?;
    Ok(u8::from(refused))
}

/// The selected oughts in spec order, except that a rig another selected rig loads comes
/// before it, so a meta-ought's drill cases can use the rig locked just before.
fn loaded_first(
    ws: &Workspace,
    selected: &[usize],
    assessments: &HashMap<usize, crate::drift::Assessment>,
) -> Vec<usize> {
    let loads: HashMap<usize, Vec<usize>> = selected
        .iter()
        .map(|&i| {
            let loaded = match assessments[&i].current {
                Some(_) => crate::rig::check(ws, i).unwrap_or_default(),
                None => Default::default(),
            };
            let deps = selected
                .iter()
                .copied()
                .filter(|&j| j != i && loaded.contains(&ws.spec.oughts[j].name))
                .collect();
            (i, deps)
        })
        .collect();
    let mut order = Vec::with_capacity(selected.len());
    while order.len() < selected.len() {
        // The first ought in spec order whose loaded rigs are all placed; load loops make
        // oughts BROKEN, so there's always one, but never loop forever.
        let next = selected
            .iter()
            .copied()
            .filter(|i| !order.contains(i))
            .find(|i| loads[i].iter().all(|d| order.contains(d)))
            .or_else(|| selected.iter().copied().find(|i| !order.contains(i)));
        order.extend(next);
    }
    order
}

fn describe(ws: &Workspace, i: usize) -> String {
    let o = &ws.spec.oughts[i];
    let when = o
        .when
        .as_ref()
        .map(|w| normalize(w.text()))
        .unwrap_or_default();
    format!("    {}: {} (when: {when})\n", o.name, normalize(&o.intent))
}

fn names(ws: &Workspace, list: &[usize]) -> String {
    let names: Vec<&str> = list
        .iter()
        .map(|&i| ws.spec.oughts[i].name.as_str())
        .collect();
    names.join(", ")
}

fn render_summary(ws: &Workspace, s: &Summary) -> String {
    if s.added.is_empty()
        && s.changed.is_empty()
        && s.deactivated.is_empty()
        && s.removed.is_empty()
        && s.rig_changed_only.is_empty()
    {
        return "No requirement changes.\n".into();
    }
    let mut t = String::new();
    if !(s.added.is_empty()
        && s.changed.is_empty()
        && s.deactivated.is_empty()
        && s.removed.is_empty())
    {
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
            "Intent changed, rig unchanged: {}\n",
            names(ws, &s.intent_changed_rig_same)
        ));
    }
    t
}
