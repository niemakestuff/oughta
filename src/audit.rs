//! Audit logs in `.oughta/audits/`: validated by every command that loads the
//! project. Ought names aren't checked against the spec: old audits may name removed oughts.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Deserializer};

use crate::error::{Error, Result};
use crate::project::Project;

/// One audit log. Most fields are only validated, never read.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct Log {
    kind: Kind,
    scope: Vec<String>,
    #[serde(default)]
    reason: Option<String>,
    initiated_by: String,
    agent: Agent,
    started_at: String,
    ended_at: String,
    finished: bool,
    #[serde(default)]
    unfinished_reason: Option<String>,
    /// Required, but may be null (no version control).
    #[serde(deserialize_with = "nullable")]
    commit: Option<String>,
    environment: Environment,
    oughts: BTreeMap<String, Hashes>,
    summary: String,
    findings: Vec<Finding>,
    #[serde(default)]
    notes: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Formal,
    Quick,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct Agent {
    model: String,
    harness: String,
    #[serde(default)]
    reasoning_effort: Option<String>,
    #[serde(default)]
    subagents: Option<String>,
}

/// Nothing else: hostnames and variables can leak secrets.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct Environment {
    os: String,
    architecture: String,
    oughta_version: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct Hashes {
    intent_hash: String,
    when_hash: String,
    rig_hash: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct Finding {
    id: u64,
    ought: String,
    kind: FindingKind,
    status: Status,
    #[serde(default)]
    earlier: Option<String>,
    evidence: String,
    suggested_fix: String,
}

#[derive(Deserialize)]
enum FindingKind {
    #[serde(rename = "OK")]
    Ok,
    #[serde(rename = "WEAKER THAN INTENT")]
    WeakerThanIntent,
    #[serde(rename = "STRICTER THAN INTENT")]
    StricterThanIntent,
    #[serde(rename = "CAN'T FAIL")]
    CantFail,
    #[serde(rename = "CUE MISSES CASES")]
    CueMissesCases,
    #[serde(rename = "CONTRACT VIOLATION")]
    ContractViolation,
    #[serde(rename = "INTENT UNCLEAR")]
    IntentUnclear,
    #[serde(rename = "INSUFFICIENT CHILDREN")]
    InsufficientChildren,
    #[serde(rename = "UNRELATED CHILD")]
    UnrelatedChild,
    #[serde(rename = "UNRECORDED DECISION")]
    UnrecordedDecision,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Status {
    New,
    StillOpen,
    Resolved,
}

/// A field that must be present but may be null.
fn nullable<'de, D: Deserializer<'de>>(d: D) -> std::result::Result<Option<String>, D::Error> {
    Option::deserialize(d)
}

/// Validates every `*.yaml` in `.oughta/audits/`; a missing folder has no logs.
pub fn validate_all(project: &Project) -> Result<()> {
    let dir = project.audits_dir();
    let entries = match std::fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(Error::io(&dir, e)),
    };
    let mut files = Vec::new();
    for entry in entries {
        let path = entry.map_err(|e| Error::io(&dir, e))?.path();
        if path.extension().is_some_and(|e| e == "yaml") && path.is_file() {
            files.push(path);
        }
    }
    files.sort();
    // Each log by ID, with its finding ids; `earlier` is checked once all logs are read.
    let mut logs = BTreeMap::new();
    for path in &files {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let file = format!(".oughta/audits/{name}");
        let text = std::fs::read_to_string(path).map_err(|e| Error::io(path, e))?;
        let log = validate(&name, &file, &text)?;
        let ids: BTreeSet<u64> = log.findings.iter().map(|f| f.id).collect();
        logs.insert(name.trim_end_matches(".yaml").to_string(), (file, log, ids));
    }
    for (own, (file, log, _)) in &logs {
        for finding in &log.findings {
            let Some(earlier) = &finding.earlier else {
                continue;
            };
            // The format was checked in `validate`.
            let (audit, id) = earlier.split_once('#').unwrap_or_default();
            let why = match logs.get(audit) {
                None => Some("there's no audit log with that ID"),
                // An ID starts with its start time, `YYYYMMDDTHHMMSSZ`.
                Some(_) if audit[..16] > own[..16] => {
                    Some("that audit log started later than this one")
                }
                Some((_, _, ids)) if !id.parse().is_ok_and(|id: u64| ids.contains(&id)) => {
                    Some("that audit log has no finding with that id")
                }
                Some(_) => None,
            };
            if let Some(why) = why {
                return Err(Error::AuditEarlierNotFound {
                    file: file.clone(),
                    id: finding.id,
                    earlier: earlier.clone(),
                    why,
                });
            }
        }
    }
    Ok(())
}

/// Parses and checks one log on its own; `name` is its file name, `file` how errors show it.
fn validate(name: &str, file: &str, text: &str) -> Result<Log> {
    let options = serde_saphyr::options! {
        strict_booleans: true,
        duplicate_keys: serde_saphyr::DuplicateKeyPolicy::Error,
    };
    let log: Log = serde_saphyr::from_str_with_options(text, options).map_err(|e| {
        let line = e.location().map(|l| l.line()).unwrap_or(0);
        Error::AuditFormat {
            file: if line > 0 {
                format!("{file}:{line}")
            } else {
                file.to_string()
            },
            message: format_message(&e.to_string(), text, line),
        }
    })?;

    let id = name
        .strip_suffix(".yaml")
        .filter(|id| is_audit_id(id))
        .ok_or_else(|| Error::AuditFileName { file: file.into() })?;
    let started_at = time(&log.started_at, file, "started_at")?;
    time(&log.ended_at, file, "ended_at")?;
    let expected = started_at.strftime("%Y%m%dT%H%M%SZ").to_string();
    if id[..16] != expected {
        return Err(Error::AuditStartedAt {
            file: file.into(),
            started_at: log.started_at.clone(),
            expected,
        });
    }

    match (log.finished, &log.unfinished_reason) {
        (false, None) => {
            return Err(Error::AuditUnfinished {
                file: file.into(),
                why: "`finished` is false, so `unfinished_reason` is required: say why the audit stopped",
            });
        }
        (true, Some(_)) => {
            return Err(Error::AuditUnfinished {
                file: file.into(),
                why: "`finished` is true, so remove `unfinished_reason`",
            });
        }
        _ => {}
    }

    let mut ids = BTreeSet::new();
    for finding in &log.findings {
        if !ids.insert(finding.id) {
            return Err(Error::AuditFindingId {
                file: file.into(),
                id: finding.id,
            });
        }
        let why = match (&finding.status, &finding.earlier) {
            (Status::New, Some(_)) => {
                Some("`status` is new, so remove `earlier`: a new finding has no earlier one")
            }
            (Status::StillOpen | Status::Resolved, None) => Some(
                "`status` is still_open or resolved, so `earlier` is required: the earlier finding, as `<audit id>#<finding id>`",
            ),
            (_, Some(earlier)) if !is_reference(earlier) => {
                Some("`earlier` must be `<audit id>#<finding id>`, like `20261102T031500Z-m81q#2`")
            }
            _ => None,
        };
        if let Some(why) = why {
            return Err(Error::AuditEarlier {
                file: file.into(),
                id: finding.id,
                why,
            });
        }
    }
    Ok(log)
}

/// The parser's message without its own position, naming the field at `line` when the message
/// doesn't name one.
fn format_message(error: &str, text: &str, line: u64) -> String {
    let first = error.lines().next().unwrap_or("");
    let first = first.strip_prefix("error: ").unwrap_or(first);
    let message = match first.split_once(": ") {
        Some((at, rest)) if at.starts_with("line ") => rest,
        _ => first,
    };
    // The position is already in front of the message.
    let message = match message.rsplit_once(" at line ") {
        Some((message, at)) if at.contains(", column ") => message,
        _ => message,
    };
    if message.starts_with("missing field") || message.starts_with("unknown field") {
        return message.to_string();
    }
    // The parser speaks to Rust programmers here ("use Option<String>").
    let message = match message {
        m if m.starts_with("cannot deserialize null into string") => "expected text, found nothing",
        "invalid u64" => "expected a whole number from 0 up",
        m => m,
    };
    let key = text
        .lines()
        .nth(usize::try_from(line.saturating_sub(1)).unwrap_or(usize::MAX))
        .and_then(|l| l.trim_start().trim_start_matches("- ").split_once(':'))
        .map(|(key, _)| key.trim())
        .filter(|key| !key.is_empty() && !key.contains(' '));
    match key {
        Some(key) if line > 0 => format!("`{key}`: {message}"),
        _ => message.to_string(),
    }
}

fn time(value: &str, file: &str, field: &'static str) -> Result<jiff::Timestamp> {
    value.parse().map_err(|_| Error::AuditTime {
        file: file.into(),
        field,
    })
}

/// `YYYYMMDDTHHMMSSZ-` and four lowercase letters or digits, like `20261217T084700Z-k3f9`.
fn is_audit_id(id: &str) -> bool {
    let b = id.as_bytes();
    b.len() == 21
        && b[..8].iter().all(u8::is_ascii_digit)
        && b[8] == b'T'
        && b[9..15].iter().all(u8::is_ascii_digit)
        && &b[15..17] == b"Z-"
        && b[17..]
            .iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
}

/// `<audit id>#<finding id>`.
fn is_reference(earlier: &str) -> bool {
    earlier
        .split_once('#')
        .is_some_and(|(audit, id)| is_audit_id(audit) && id.parse::<u64>().is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audit_ids() {
        assert!(is_audit_id("20261217T084700Z-k3f9"));
        for bad in [
            "20261217T084700Z-K3F9",
            "20261217T084700Z-k3f",
            "20261217T084700Z-k3f9x",
            "20261217T084700-k3f9",
            "2026121xT084700Z-k3f9",
            "20261217T084700Z_k3f9",
        ] {
            assert!(!is_audit_id(bad), "{bad}");
        }
        assert!(is_reference("20261217T084700Z-k3f9#12"));
        for bad in [
            "20261217T084700Z-k3f9",
            "20261217T084700Z-k3f9#",
            "x#1",
            "20261217T084700Z-k3f9#a",
        ] {
            assert!(!is_reference(bad), "{bad}");
        }
    }
}
