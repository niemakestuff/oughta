//! Helpers of the unit tests of src/rig/, wherever they live now.
#![allow(dead_code, unused_imports)]

use super::*;
use crate::command::{CommandError, CommandErrorKind, CommandOutput, ProcessTracker};
use crate::rig::context::{
    ContextRole, Member, PreviousData, ResultError, StarCmdError, StarFixtureError, StarOutput,
    StarPrevious, StarResult, StarTime, TimeData, context_type,
};
use crate::rig::fixture::{SharedFixtureError, SharedFixtureErrorKind};
use starlark::docs::DocType;
use starlark::values::StarlarkValue;

/// What a name of the rig API names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Kind {
    /// A global: a type, or `Rig` and `Verdict`.
    Global,
    /// A member that is a value, such as `ought_name`, or a verdict kind, such as `Fail`.
    Value,
    /// A member that is a method, such as `run_command`.
    Method,
    /// A parameter of a method, such as `timeout_in_ms`.
    Parameter,
}

/// A name of the rig API: `owner` is the type it belongs to ("" for a global), or the method for
/// a parameter (`Context.run_command`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct ApiName {
    pub kind: Kind,
    pub owner: String,
    pub name: String,
}

impl std::fmt::Display for ApiName {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self.owner.as_str() {
            "" => f.write_str(&self.name),
            owner => write!(f, "{owner}.{}", self.name),
        }
    }
}

/// The names oughta adds to Starlark, besides Starlark's own and its extensions'.
pub(super) fn own_globals() -> Vec<String> {
    let starlark: BTreeSet<String> = GlobalsBuilder::extended_by(&[
        LibraryExtension::RecordType,
        LibraryExtension::Json,
        LibraryExtension::Typing,
        LibraryExtension::Print,
    ])
    .build()
    .names()
    .map(|n| n.as_str().to_string())
    .collect();
    GLOBALS
        .names()
        .map(|n| n.as_str().to_string())
        .filter(|n| !starlark.contains(n))
        .collect()
}

/// The members a value has at runtime, as a set.
fn runtime_members(members: Vec<String>) -> BTreeSet<String> {
    members.into_iter().collect()
}

/// A context value for `role`, to list its members.
fn sample_context(role: ContextRole) -> Ctx {
    let now = TimeData::local(jiff::Timestamp::UNIX_EPOCH);
    Ctx {
        inner: Arc::new(CtxInner {
            role,
            ought_name: "x".into(),
            root: PathBuf::from("."),
            env: Arc::new(ReadingEnv {
                project_root: PathBuf::from("."),
                now,
                tracker: Arc::new(ProcessTracker::default()),
                minimal_env: Vec::new(),
                other_rigs: None,
                in_drill: false,
                fixtures: None,
                outside_tests: Mutex::default(),
            }),
            deadline: Arc::new(Mutex::new(Instant::now())),
            declared_env: Vec::new(),
            previous: None,
            store: Arc::new(Mutex::new(StoreSlot::default())),
            store_ty: None,
            store_records: Vec::new(),
            writable: false,
            loaded: Arc::new(LoadedRigs::default()),
        }),
    }
}

/// Every name of the rig API: the globals oughta adds, every type the typechecker knows with its
/// members, the verdict kinds, the `Rig` methods and the parameters of every method. Panics if
/// a value's members at runtime aren't exactly its type's, so nothing escapes the list.
pub(super) fn rig_api() -> Vec<ApiName> {
    // Make every type: the contexts of each role, with and without a store type, and the rest.
    for role in ContextRole::ALL {
        context_type(role, None);
        context_type(role, Some(&Ty::string()));
    }
    context_type(ContextRole::SharedFixture, None);
    for t in context::type_names() {
        (t.ty)();
    }
    LazyLock::force(&TY_VERDICT);
    let mut out = BTreeSet::new();
    let mut add = |kind, owner: &str, name: &str| {
        out.insert(ApiName {
            kind,
            owner: owner.to_string(),
            name: name.to_string(),
        });
    };
    for g in own_globals() {
        add(Kind::Global, "", &g);
    }
    let mut typed: HashMap<String, BTreeSet<String>> = HashMap::new();
    for (name, fields) in types::made_types() {
        // The parameter type of an uncallable kind, named to explain a refused call.
        if name.contains(' ') {
            continue;
        }
        // A verdict kind, such as `Verdict.Fail`: a member of `Verdict`.
        if let Some((owner, kind)) = name.split_once('.') {
            add(Kind::Value, owner, kind);
            continue;
        }
        // `Context[str]`: a `Context`.
        let owner = name.split('[').next().unwrap().to_string();
        for (field, ty) in &fields {
            let kind = match ty.as_function() {
                Some(_) => Kind::Method,
                None => Kind::Value,
            };
            add(kind, &owner, field);
            typed
                .entry(owner.clone())
                .or_default()
                .insert(field.clone());
        }
    }
    for member in Member::ALL {
        for p in member.parameters().0 {
            add(Kind::Parameter, &format!("Context.{}", member.name()), p);
        }
    }
    for p in fixture::PARAMETERS {
        add(Kind::Parameter, "SharedFixture", p);
    }
    let rig = DocType::from_starlark_value::<builder::RigValue<'static>>();
    for (name, member) in &rig.members {
        add(Kind::Method, "Rig", name);
        if let DocMember::Function(f) = member {
            for p in f.params.regular_params() {
                add(Kind::Parameter, &format!("Rig.{name}"), &p.name);
            }
        }
    }
    // What each value has at runtime is what its type says.
    let now = TimeData::local(jiff::Timestamp::UNIX_EPOCH);
    let output = CommandOutput {
        exit_code: 0,
        standard_output: String::new(),
        standard_error: String::new(),
    };
    let error = CommandError {
        kind: CommandErrorKind::NotFound,
        message: String::new(),
    };
    let previous = PreviousData {
        verdict_kind: VerdictKind::Pass,
        read_at: now.clone(),
        last_passed_at: None,
    };
    let fixture_error = SharedFixtureError {
        kind: SharedFixtureErrorKind::Failed,
        message: String::new(),
    };
    let ok = StarResult(Ok(context::ResultValue::Text(String::new())));
    let err = StarResult(Err(ResultError::Command(error.clone())));
    let verdict = StarVerdict {
        kind: VerdictKind::Fail,
        reason: Some("why".into()),
    };
    let runtime: Vec<(&str, BTreeSet<String>)> = vec![
        ("Time", runtime_members(StarTime(now.clone()).dir_attr())),
        (
            "PreviousReading",
            runtime_members(StarPrevious(previous.clone()).dir_attr()),
        ),
        (
            "CommandOutput",
            runtime_members(StarOutput(output.clone()).dir_attr()),
        ),
        (
            "CommandError",
            runtime_members(StarCmdError(error.clone()).dir_attr()),
        ),
        (
            "SharedFixtureError",
            runtime_members(StarFixtureError(fixture_error.clone()).dir_attr()),
        ),
        (
            "Result",
            runtime_members([ok.dir_attr(), err.dir_attr()].concat()),
        ),
        // A helper's `Context` has the members of a cue's.
        (
            "Context",
            runtime_members(sample_context(ContextRole::Cue).dir_attr()),
        ),
        (
            "CueContext",
            runtime_members(sample_context(ContextRole::Cue).dir_attr()),
        ),
        (
            "ProbeContext",
            runtime_members(sample_context(ContextRole::Probe).dir_attr()),
        ),
        (
            "SharedFixtureContext",
            runtime_members(sample_context(ContextRole::SharedFixture).dir_attr()),
        ),
        ("Verdict", runtime_members(verdict.dir_attr())),
    ];
    for (owner, members) in runtime {
        assert_eq!(
            typed.get(owner),
            Some(&members),
            "{owner}'s members at runtime aren't its type's"
        );
    }
    out.into_iter().collect()
}

/// The words of a name: `run_command` and `CommandOutput` give run, command and command, output.
pub(super) fn words(name: &str) -> Vec<String> {
    let mut out = Vec::new();
    for part in name.split('_').filter(|p| !p.is_empty()) {
        let mut word = String::new();
        for c in part.chars() {
            if c.is_ascii_uppercase() && !word.is_empty() {
                out.push(std::mem::take(&mut word));
            }
            word.push(c.to_ascii_lowercase());
        }
        out.push(word);
    }
    out
}
