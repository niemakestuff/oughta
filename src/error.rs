//! The one error enum, and the only place a coded message is written: the drift messages
//! (E02xx) and the reason of a cue over its time limit (E0420) are variants too, shown but never
//! returned. Every variant carries its stable code; `oughta help CODE` prints the long
//! explanation from `docs/errors/CODE.md`. Every error that stops a command exits 2, except
//! E0703 (interrupted, 130) and E0704 (a crash, 3).

use std::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(
        "E0101: no oughta project here: no `.oughta/` in this directory or any parent. Run `oughta init` to create one"
    )]
    NoProject,
    #[error("E0102: `{0}` is not an ought in the spec. Run `oughta status` to list the oughts")]
    UnknownTarget(String),
    #[error(
        "E0103: `oughta {0}` refuses to run inside a rig of the same project (OUGHTA_IS_RUNNING names this project). Load the rig with `load(\"rig:NAME\", ...)` instead"
    )]
    NestedRun(&'static str),
    #[error("E0104: {path}: {message}")]
    Io { path: String, message: String },
    #[error(
        "E0105: unknown help topic `{0}`. {meant}Run `oughta help` to list the topics, or run `oughta help search {0}`",
        meant = .1.as_ref().map_or(String::new(), |m| format!("Did you mean `{m}`? "))
    )]
    UnknownTopic(String, Option<String>),
    #[error(
        "E0106: --drift {0} is not allowed here: {why}. Allowed: MISSING, STALE, MODIFIED",
        why = if *.0 == "OK" { "OK oughts are always read" } else { "there's nothing valid to run" }
    )]
    DriftNotRunnable(&'static str),

    #[error("E0201: {name} is MISSING: {}", missing_next(.name, *.rig_exists))]
    Missing { name: String, rig_exists: bool },
    #[error(
        "E0202: {0} is WIP but still locked, so it counts as not passing. Run: oughta lock {0}"
    )]
    WipStillLocked(String),
    #[error(
        "E0203: {name} is STALE: its {} since it was locked. {}, then run: oughta lock {name}",
        crate::drift::stale_what(*.intent, *.checked),
        stale_rebuild(*.intent, *.checked)
    )]
    Stale {
        name: String,
        intent: bool,
        checked: bool,
    },
    #[error(
        "E0204: {0} is MODIFIED: its rig changed since it was locked. Review the change, then run: oughta lock {0}"
    )]
    Modified(String),
    #[error(
        "E0205: {name} is BROKEN: {why}. Fix .oughta/rigs/{name}/, then run: oughta lock {name}"
    )]
    Broken { name: String, why: String },
    #[error(
        "E0206: {0} is an ORPHAN: it has a lock entry or rig folder but isn't a concrete ought. Run: oughta lock"
    )]
    Orphan(String),

    #[error("E0301: {at}: {message}")]
    SpecYaml { at: String, message: String },
    #[error("E0302: {at}: spec files end in `.yaml`; rename this file to `.yaml`")]
    SpecYml { at: String },
    #[error(
        "E0303: {at}: `{key}` is not a field, and a child ought must be a map. The fields are intent, checked and wip{renamed}",
        renamed = if key == "when" { ". `when` was renamed `checked`: see `oughta help upgrade`" } else { "" }
    )]
    SpecNotAField { at: String, key: String },
    /// `holds_itself`: a file whose top level, with no intent, has a key with the file's name.
    #[error(
        "E0304: {at}: ought `{name}` needs an `intent`: a non-empty string{}",
        if *.holds_itself { format!(". `{name}.yaml` is already the ought `{name}`: put its fields at the top level") } else { String::new() }
    )]
    SpecIntent {
        at: String,
        name: String,
        holds_itself: bool,
    },
    #[error("E0305: {at}: `checked` of `{name}` must be a non-empty string{hint}")]
    SpecChecked {
        at: String,
        name: String,
        hint: String,
    },
    #[error(
        "E0306: {at}: ought `{name}` has a `checked` and children. An ought with `checked` is concrete and has no children; remove `checked` to make it abstract, or move the children"
    )]
    SpecCheckedAndChildren { at: String, name: String },
    #[error("E0307: {at}: `wip` of `{name}` must be true or false")]
    SpecWip { at: String, name: String },
    #[error(
        "E0308: {at}: ought `{name}` has no `checked` and no children. Add `checked` to make it concrete, add child oughts, or mark it `wip: true` while it's being planned"
    )]
    SpecNoChildren { at: String, name: String },
    #[error("E0309: {at}: the file is empty; a spec file holds an ought: at least an `intent`")]
    SpecEmptyFile { at: String },
    #[error(
        "E0310: {at}: `{name}` is not a valid ought name. Names are lowercase letters, digits and `_`"
    )]
    SpecName { at: String, name: String },
    #[error("E0311: {at}: `{name}` can't be an ought name: {why}")]
    SpecReservedName {
        at: String,
        name: String,
        why: &'static str,
    },
    #[error(
        "E0312: ought name `{name}` is used twice: at {first} and at {second}. Names are unique across the whole spec"
    )]
    SpecDuplicate {
        name: String,
        first: String,
        second: String,
    },
    #[error("E0313: {at}: a spec file must hold a map of fields and child oughts")]
    SpecNotAMap { at: String },
    #[error(
        "E0314: oughts is a file; the spec is the directory oughts/, holding .yaml files. Move the file into oughts/ as a .yaml file"
    )]
    SpecOughtsFile,
    #[error(
        "E0315: {at}: a symbolic link checked out as a plain file: it holds only the path `{target}`, so the spec would miss what it links to. Turn on links with `git config core.symlinks true` (on Windows, also Developer Mode or git run as administrator), then run `git checkout -- {at}` from the project root"
    )]
    SpecLinkAsFile { at: String, target: String },

    #[error(
        "E0501: .oughta/oughta.lock has merge-conflict markers. Resolve the conflict (keep either side), then run `oughta lock`"
    )]
    LockConflict,
    #[error(
        "E0502: .oughta/oughta.lock is damaged: {0}. It's written only by oughta: restore it from version control, then run `oughta lock`"
    )]
    LockDamaged(String),
    #[error(
        "E0503: .oughta/oughta.lock has format version {found}, but this oughta reads only format version {supported}. Install a newer oughta"
    )]
    LockNewer { found: u64, supported: u32 },
    #[error(
        "E0504: .oughta/oughta.lock has format version {found}, from an older oughta, and this oughta reads only format version {supported}. Run `oughta lock` to lock every ought anew (`oughta help upgrade`)"
    )]
    LockOlder { found: u64, supported: u32 },

    #[error(
        "E0601: {file}: not a valid audit log: {message}. Fix it; `oughta help audit` lists the fields"
    )]
    AuditFormat { file: String, message: String },
    #[error(
        "E0602: {file}: an audit log's file name is its ID: its start time in UTC, `-` and four lowercase letters or digits, like `20261217T084700Z-k3f9.yaml`. Rename the file to match its `started_at`"
    )]
    AuditFileName { file: String },
    #[error(
        "E0603: {file}: `started_at` is {started_at}, but the file name says another time. Rename the file to `{expected}-` plus its four characters and `.yaml`"
    )]
    AuditStartedAt {
        file: String,
        started_at: String,
        expected: String,
    },
    #[error(
        "E0604: {file}: `{field}` must be a time with a time zone, like `2026-12-17T08:47:00Z`; fix the value"
    )]
    AuditTime { file: String, field: &'static str },
    #[error("E0605: {file}: {why}")]
    AuditUnfinished { file: String, why: &'static str },
    #[error("E0606: {file}: finding {id}: {why}")]
    AuditEarlier {
        file: String,
        id: u64,
        why: &'static str,
    },
    #[error(
        "E0607: {file}: finding {id}: `earlier` is {earlier}, but {why}. Point `earlier` at an existing finding, as `<audit id>#<finding id>`"
    )]
    AuditEarlierNotFound {
        file: String,
        id: u64,
        earlier: String,
        why: &'static str,
    },
    #[error("E0608: {file}: two findings have `id` {id}. Give each finding of a log its own id")]
    AuditFindingId { file: String, id: u64 },
    #[error(
        "E0609: {file}: `ended_at` is {ended_at}, before `started_at` {started_at}. Fix the times: an audit ends after it starts"
    )]
    AuditEndedBeforeStart {
        file: String,
        started_at: String,
        ended_at: String,
    },
    #[error("E0610: {file}: {}", audit_format_version(*.found, *.supported))]
    AuditFormatVersion {
        file: String,
        found: Option<u64>,
        supported: u64,
    },

    #[error("E0701: runs in progress; retry when they finish")]
    RunsInProgress,
    #[error(
        "E0702: the rigs' state/ folders aren't git-ignored, and probe output can contain secrets. Run `oughta init` to restore .oughta/.gitignore, or remove any `!` rule that un-ignores them"
    )]
    StateNotIgnored,
    #[error(
        "E0420: the cue for {0} took over 1s. Cues must be very fast; move slow work into the probe"
    )]
    CueTimedOut(String),
    /// What was stuck, as in "`NAME`: its rig", and the command to run once it's fixed.
    #[error(
        "E0421: {0} was still running 5 seconds after its time limit without reaching a statement (typechecking that grows without end, or one long built-in call), so oughta stopped: the processes rigs started were killed and nothing was written. Fix it, then run `{1}`"
    )]
    Stuck(String, String),
    #[error("E0703: interrupted; nothing from this run was written")]
    Interrupted,
    /// A panic, with its location and message: a bug in oughta, never a verdict or a user error.
    #[error(
        "E0704: oughta crashed, a bug in oughta: report it with this message (`oughta help feedback`). Panic at {0}"
    )]
    Crashed(String),

    #[error(
        "E0801: already inside the oughta project at `{0}`; a nested project would take over commands run from this folder. Create it from a terminal, where `oughta init` asks first"
    )]
    InitNested(String),
    #[error(
        "E0802: AGENTS.md has an unmatched oughta marker: `<!-- oughta:start -->` and `<!-- oughta:end -->` must both be there, in that order. Fix or remove them, then run `oughta init` again"
    )]
    AgentsMdMarkers,
}

impl Error {
    /// The stable code, for example `E0101`.
    pub fn code(&self) -> String {
        self.to_string()[..5].to_string()
    }

    /// E0104 for `path`, named from the project root (see `project::shown_path`).
    pub fn io(path: impl AsRef<Path>, error: impl std::fmt::Display) -> Error {
        Error::Io {
            path: crate::project::shown_path(path.as_ref()),
            message: error.to_string(),
        }
    }
}

/// What E0201 says to do: build the rig, or check and lock the one there.
fn missing_next(name: &str, rig_exists: bool) -> String {
    if rig_exists {
        format!(
            "its rig isn't locked yet. Check it with its drill cases: oughta drill {name} --drift MISSING, then run: oughta lock {name}"
        )
    } else {
        format!(
            "it has no rig yet. Build .oughta/rigs/{name}/rig.star, then run: oughta lock {name}"
        )
    }
}

/// What E0610 says about an audit log's `format_version`, `found` or missing.
fn audit_format_version(found: Option<u64>, supported: u64) -> String {
    match found {
        None => format!(
            "the audit log has no `format_version`: it's from an older oughta, and this one reads only format version {supported}. Update it as `oughta help upgrade` says"
        ),
        Some(found) if found > supported => format!(
            "`format_version` is {found}, from a newer oughta, and this one reads only format version {supported}. Install a newer oughta"
        ),
        Some(found) => format!(
            "`format_version` is {found}, from an older oughta, and this one reads only format version {supported}. Update the log as `oughta help upgrade` says"
        ),
    }
}

/// What E0203 says to rebuild: what a changed intent and a changed `checked` each feed.
fn stale_rebuild(intent: bool, checked: bool) -> &'static str {
    match (intent, checked) {
        (true, true) => "Rebuild the probe and the cue",
        (true, false) => "Rebuild the probe",
        _ => "Rebuild the cue",
    }
}

pub type Result<T> = std::result::Result<T, Error>;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/every_error_code_has_a_page/unit.rs"]
mod every_error_code_has_a_page;
