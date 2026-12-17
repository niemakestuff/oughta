//! `oughta history`: past readings, or timing stats per ought. Read-only.

use std::io::Write;

use serde_json::json;

use crate::cli::{Format, HistoryArgs};
use crate::drift::Workspace;
use crate::error::{Error, Result};
use crate::report::{self, Line};
use crate::state::{self, HistoryLine};
use crate::verdict::VerdictKind;

/// Timing stats of one rig version of an ought.
struct Stats {
    rig_hash: String,
    readings: usize,
    last: u64,
    median: u64,
    max: u64,
}

fn stats(lines: &[HistoryLine]) -> Vec<Stats> {
    let mut groups: Vec<(String, Vec<u64>)> = Vec::new();
    for l in lines {
        let Some(ms) = l.probe_ms else { continue };
        match groups.iter_mut().find(|(h, _)| *h == l.rig_hash) {
            Some((_, v)) => v.push(ms),
            None => groups.push((l.rig_hash.clone(), vec![ms])),
        }
    }
    groups
        .into_iter()
        .map(|(rig_hash, times)| {
            let last = *times.last().unwrap();
            let mut sorted = times.clone();
            sorted.sort_unstable();
            let n = sorted.len();
            let median = if n % 2 == 1 {
                sorted[n / 2]
            } else {
                sorted[n / 2 - 1].midpoint(sorted[n / 2])
            };
            Stats {
                rig_hash,
                readings: n,
                last,
                median,
                max: *sorted.last().unwrap(),
            }
        })
        .collect()
}

/// The first 12 characters, whatever a hand-edited line holds.
fn short(hash: &str) -> &str {
    let h = hash.strip_prefix("sha256:").unwrap_or(hash);
    h.char_indices().nth(12).map_or(h, |(end, _)| &h[..end])
}

fn secs(ms: u64) -> String {
    format!("{:.1}s", ms as f64 / 1000.0)
}

pub fn history(ws: &Workspace, args: &HistoryArgs, out: &mut dyn Write) -> Result<u8> {
    let selected = ws.spec.resolve(&args.targets)?;
    let mut doc = Vec::new();
    let mut lines = Vec::new();
    for i in selected {
        let name = &ws.spec.oughts[i].name;
        let all = state::read_history(&ws.project, name);
        let recent = &all[all.len().saturating_sub(args.n.get())..];
        if args.stats {
            let st = stats(recent);
            if args.format == Format::Json {
                doc.push(json!({
                    "name": name,
                    "stats": st.iter().map(|s| json!({
                        "rig_hash": s.rig_hash, "readings": s.readings,
                        "last_probe_ms": s.last, "median_probe_ms": s.median, "max_probe_ms": s.max,
                    })).collect::<Vec<_>>(),
                }));
            } else {
                for s in &st {
                    lines.push(Line::plain(
                        "·",
                        "",
                        name,
                        0,
                        &format!(
                            "rig {} · {} readings · last {} · median {} · max {}",
                            short(&s.rig_hash),
                            s.readings,
                            secs(s.last),
                            secs(s.median),
                            secs(s.max)
                        ),
                    ));
                }
            }
            continue;
        }
        if args.format == Format::Json {
            doc.push(json!({ "name": name, "readings": recent }));
            continue;
        }
        for h in recent.iter().rev() {
            let kind = VerdictKind::parse(&h.verdict).unwrap_or(VerdictKind::Error);
            let when = h
                .read_at
                .parse::<jiff::Timestamp>()
                .map(|t| report::ago(&t))
                .unwrap_or_else(|_| h.read_at.clone());
            let took = h.probe_ms.map(secs).unwrap_or_else(|| "cue".into());
            let mut l = Line::verdict(kind, name, 0, &format!("{when} · {took}"));
            if !h.reason.is_empty() {
                l.extra.push(h.reason.clone());
            }
            lines.push(l);
        }
    }
    if args.format == Format::Json {
        let key = if args.stats { "stats" } else { "history" };
        writeln!(
            out,
            "{}",
            serde_json::to_string_pretty(&json!({ key: doc })).unwrap()
        )
        .map_err(|e| Error::io("<stdout>", e))?;
    } else {
        if lines.is_empty() {
            // --stats skips readings with no probe time: there may be readings all the same.
            let note = if args.stats {
                "no probe times yet"
            } else {
                "no readings yet"
            };
            lines.push(Line::note(note));
        }
        report::print_lines(out, &lines)?;
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_hashes_never_split_a_character() {
        assert_eq!(short("sha256:0123456789abcdef"), "0123456789ab");
        assert_eq!(short("sha256:aéééééé"), "aéééééé");
        assert_eq!(short("ééééééééééééééé"), "éééééééééééé");
        assert_eq!(short("abc"), "abc");
    }
}
