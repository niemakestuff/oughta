//! `oughta status`: the ought tree with drift, last verdicts and derived verdicts.

use std::io::Write;

use serde_json::{Value, json};

use crate::cli::{DriftName, Format, StatusArgs};
use crate::drift::{Assessment, Drift, Workspace};
use crate::error::{Error, Result};
use crate::report::{self, Line};
use crate::state;
use crate::verdict::VerdictKind;

/// What `status` knows about one concrete ought.
pub struct Concrete {
    pub assessment: Assessment,
    /// The last verdict that counts, with when it was read.
    pub last: Option<state::Last>,
}

/// The concrete oughts `needed` says, assessed on all cores and indexed like `ws.spec.oughts`
/// (`None` for abstract ones and those not needed).
pub fn assess_all(ws: &Workspace, needed: &[bool]) -> Vec<Option<Concrete>> {
    let concrete: Vec<usize> = ws
        .spec
        .concrete()
        .into_iter()
        .filter(|&i| needed[i])
        .collect();
    let found = crate::drift::par_map(concrete.len(), |k| {
        let i = concrete[k];
        let assessment = ws.assess(i);
        let last = state::last_that_counts(ws, i, &assessment);
        Concrete { assessment, last }
    });
    let mut all: Vec<Option<Concrete>> = (0..ws.spec.oughts.len()).map(|_| None).collect();
    for (i, c) in concrete.into_iter().zip(found) {
        all[i] = Some(c);
    }
    all
}

/// Why a concrete ought counts as UNKNOWN in a derived verdict, in the order a group's detail
/// lists them.
#[derive(Clone, Copy)]
enum Cause {
    NotLocked,
    Changed,
    Broken,
    WipLocked,
    NotRead,
    Unknown,
}

impl Cause {
    const ALL: [Cause; 6] = [
        Cause::NotLocked,
        Cause::Changed,
        Cause::Broken,
        Cause::WipLocked,
        Cause::NotRead,
        Cause::Unknown,
    ];

    fn words(self) -> &'static str {
        match self {
            Cause::NotLocked => "not locked yet",
            Cause::Changed => "changed since lock",
            Cause::Broken => "broken",
            Cause::WipLocked => "WIP still locked",
            Cause::NotRead => "not read yet",
            Cause::Unknown => "UNKNOWN",
        }
    }
}

/// What each concrete descendant of `i` that counts adds to its derived verdict: a drifted,
/// unread or still-locked WIP one counts as UNKNOWN, with the cause.
fn counting<'a>(
    ws: &'a Workspace,
    all: &'a [Option<Concrete>],
    i: usize,
) -> impl Iterator<Item = (VerdictKind, Cause)> + 'a {
    ws.spec.concrete_under(i).into_iter().filter_map(move |d| {
        let ought = &ws.spec.oughts[d];
        if ought.is_wip() && !ws.lock.oughts.contains_key(&ought.name) {
            return None;
        }
        let c = all[d].as_ref().expect("concrete");
        Some(match (&c.assessment.drift, &c.last) {
            (Drift::Ok, Some(last)) => (last.kind, Cause::Unknown),
            (Drift::Ok, None) => (VerdictKind::Unknown, Cause::NotRead),
            (Drift::Missing, _) => (VerdictKind::Unknown, Cause::NotLocked),
            (Drift::Stale { .. } | Drift::Modified, _) => (VerdictKind::Unknown, Cause::Changed),
            (Drift::Wip { .. }, _) => (VerdictKind::Unknown, Cause::WipLocked),
            (Drift::Broken(_) | Drift::Orphan, _) => (VerdictKind::Unknown, Cause::Broken),
        })
    })
}

/// The derived verdict of an abstract ought (G22): the worst of its concrete descendants that
/// count, a drifted, unread or still-locked WIP one counting as UNKNOWN. `None` = WIP.
pub fn derived(ws: &Workspace, all: &[Option<Concrete>], i: usize) -> Option<VerdictKind> {
    counting(ws, all, i).map(|(kind, _)| kind).max()
}

/// The detail of an abstract ought: when its derived verdict is UNKNOWN, how many concrete
/// oughts under it make it so, by cause ("2 oughts not locked yet, 1 not read yet"); else empty.
fn group_detail(ws: &Workspace, all: &[Option<Concrete>], i: usize) -> String {
    if derived(ws, all, i) != Some(VerdictKind::Unknown) {
        return String::new();
    }
    let mut counts = [0usize; Cause::ALL.len()];
    for (kind, cause) in counting(ws, all, i) {
        if kind == VerdictKind::Unknown {
            counts[cause as usize] += 1;
        }
    }
    let mut parts = Vec::new();
    for (cause, n) in Cause::ALL.into_iter().zip(counts) {
        if n == 0 {
            continue;
        }
        let noun = match (parts.is_empty(), n) {
            (false, _) => "",
            (true, 1) => " ought",
            (true, _) => " oughts",
        };
        parts.push(format!("{n}{noun} {}", cause.words()));
    }
    parts.join(", ")
}

pub fn status(ws: &Workspace, args: &StatusArgs, out: &mut dyn Write) -> Result<u8> {
    // Each target once, in the order given.
    let mut targets = Vec::new();
    for t in ws.spec.target_indexes(&args.targets)? {
        if !targets.contains(&t) {
            targets.push(t);
        }
    }
    // With targets, only the oughts under them: no other rig is loaded.
    let mut needed = vec![targets.is_empty(); ws.spec.oughts.len()];
    for &t in &targets {
        for i in ws.spec.subtree(t) {
            needed[i] = true;
        }
    }
    let all = assess_all(ws, &needed);
    let filter = &args.drift;
    let matches = |i: usize| -> bool {
        match &all[i] {
            Some(c) => {
                filter.is_empty()
                    || filter
                        .iter()
                        .any(|f| f.as_str() == c.assessment.drift.name())
            }
            // A childless abstract ought is WIP: still being planned.
            None => {
                ws.spec.oughts[i].children.is_empty()
                    && (filter.is_empty() || filter.contains(&DriftName::Wip))
            }
        }
    };
    // Each top with the level it sits at: a target is level 0 of its own view; with no
    // targets the spec root is level 0, so the top-level oughts are level 1.
    let tops: Vec<(usize, usize)> = if targets.is_empty() {
        ws.spec.roots().map(|r| (r, 1)).collect()
    } else {
        targets.iter().map(|&t| (t, 0)).collect()
    };
    // The oughts each view shows, in tree order. Worked out view by view: an ought under two
    // targets shows in each view only within that view's depth.
    let mut shown = vec![false; ws.spec.oughts.len()];
    let mut views: Vec<Vec<usize>> = Vec::new();
    for &(top, level) in &tops {
        mark(ws, top, level, args.depth, &matches, &mut shown);
        let view: Vec<usize> = ws
            .spec
            .subtree(top)
            .into_iter()
            .filter(|&i| shown[i])
            .collect();
        for &i in &view {
            shown[i] = false;
        }
        views.push(view);
    }
    let orphans =
        if args.targets.is_empty() && (filter.is_empty() || filter.contains(&DriftName::Orphan)) {
            ws.orphans()
        } else {
            Vec::new()
        };

    match args.format {
        Format::Json => {
            // Every ought some view shows, once, in tree order.
            for &i in views.iter().flatten() {
                shown[i] = true;
            }
            let mut entries = Vec::new();
            for i in (0..ws.spec.oughts.len()).filter(|&i| shown[i]) {
                entries.push(json_entry(ws, &all, i));
            }
            let doc = json!({ "oughts": entries, "orphans": orphans });
            writeln!(out, "{}", serde_json::to_string_pretty(&doc).unwrap())
                .map_err(|e| Error::io("<stdout>", e))?;
        }
        Format::Human => {
            let mut lines = Vec::new();
            for (&(top, _), view) in tops.iter().zip(&views) {
                let base_depth = ws.spec.oughts[top].depth;
                for &i in view {
                    let indent = ws.spec.oughts[i].depth - base_depth;
                    lines.push(human_line(ws, &all, i, indent, args.verbose));
                }
            }
            for name in &orphans {
                lines.push(Line::drift("ORPHAN", name, 0, &Drift::Orphan.detail()));
            }
            if lines.is_empty() {
                lines.push(Line::note("nothing to show"));
            }
            report::print_lines(out, &lines)?;
        }
    }
    Ok(0)
}

/// Marks `i` and its descendants within `max_depth` levels, keeping only concrete oughts that
/// match the filter, childless WIP abstract ones likewise, and the abstract ones above them. Returns whether anything was marked.
fn mark(
    ws: &Workspace,
    i: usize,
    level: usize,
    max_depth: Option<usize>,
    matches: &dyn Fn(usize) -> bool,
    shown: &mut [bool],
) -> bool {
    let ought = &ws.spec.oughts[i];
    if ought.children.is_empty() {
        if matches(i) && max_depth.is_none_or(|d| level <= d) {
            shown[i] = true;
        }
        return matches(i);
    }
    let mut any = false;
    for &c in &ought.children {
        any |= mark(ws, c, level + 1, max_depth, matches, shown);
    }
    if any && max_depth.is_none_or(|d| level <= d) {
        shown[i] = true;
    }
    any
}

fn human_line(
    ws: &Workspace,
    all: &[Option<Concrete>],
    i: usize,
    indent: usize,
    verbose: bool,
) -> Line {
    let ought = &ws.spec.oughts[i];
    let mut line = match &all[i] {
        None => match derived(ws, all, i) {
            Some(kind) => Line::verdict(kind, &ought.name, indent, &group_detail(ws, all, i)),
            None => Line::wip(&ought.name, indent, ""),
        },
        Some(c) => match (&c.assessment.drift, &c.last) {
            (Drift::Ok, Some(last)) => {
                Line::verdict(last.kind, &ought.name, indent, &report::ago(&last.read_at))
            }
            (Drift::Ok, None) => Line::plain("·", "OK", &ought.name, indent, &detail(c)),
            (Drift::Wip { .. }, _) => Line::wip(&ought.name, indent, &detail(c)),
            (drift, _) => Line::drift(drift.name(), &ought.name, indent, &detail(c)),
        },
    };
    if verbose {
        if !ought.intent.is_empty() {
            line.extra
                .push(format!("intent: {}", crate::hash::normalize(&ought.intent)));
        }
        if let Some(checked) = &ought.checked {
            line.extra.push(format!(
                "checked: {}",
                crate::hash::normalize(checked.text())
            ));
        }
    }
    line
}

/// The detail a concrete ought's human line shows, but the reading time: empty for none. JSON
/// gives the same text as `detail`.
fn detail(c: &Concrete) -> String {
    match (&c.assessment.drift, &c.last) {
        (Drift::Ok, Some(_)) => String::new(),
        (Drift::Ok, None) => "not read yet".into(),
        (drift, _) => drift.detail(),
    }
}

fn json_entry(ws: &Workspace, all: &[Option<Concrete>], i: usize) -> Value {
    let ought = &ws.spec.oughts[i];
    let parent = ought.parent.map(|p| ws.spec.oughts[p].name.clone());
    let intent = crate::hash::normalize(&ought.intent);
    match &all[i] {
        None => {
            let verdict = derived(ws, all, i).map(|k| k.name()).unwrap_or("WIP");
            let mut entry = json!({ "name": ought.name, "kind": "abstract", "parent": parent,
                                    "verdict": verdict, "intent": intent });
            let detail = group_detail(ws, all, i);
            if !detail.is_empty() {
                entry
                    .as_object_mut()
                    .unwrap()
                    .insert("detail".into(), json!(detail));
            }
            entry
        }
        Some(c) => {
            let drift = &c.assessment.drift;
            let verdict = match (drift, &c.last) {
                (Drift::Ok, Some(last)) => Some(last.kind.name()),
                _ => None,
            };
            let checked = ought
                .checked
                .as_ref()
                .map(|w| crate::hash::normalize(w.text()));
            let mut entry = json!({ "name": ought.name, "kind": "concrete", "parent": parent,
                                    "drift": drift.name(), "verdict": verdict,
                                    "intent": intent, "checked": checked });
            let map = entry.as_object_mut().unwrap();
            let needs: Option<Vec<&str>> = match drift {
                Drift::Missing => {
                    let always = matches!(ought.checked, Some(crate::spec::Checked::Always));
                    Some(if always {
                        vec!["probe"]
                    } else {
                        vec!["cue", "probe"]
                    })
                }
                Drift::Stale { intent, checked } => {
                    let mut n = Vec::new();
                    if *checked {
                        n.push("cue");
                    }
                    if *intent {
                        n.push("probe");
                    }
                    Some(n)
                }
                _ => None,
            };
            if let Some(needs) = needs {
                map.insert("needs".into(), json!(needs));
            }
            if !matches!(drift, Drift::Ok | Drift::Wip { .. }) {
                map.insert("rig_exists".into(), json!(c.assessment.rig_exists));
            }
            let detail = detail(c);
            if !detail.is_empty() {
                map.insert("detail".into(), json!(detail));
            }
            entry
        }
    }
}
