//! `Context`: everything of oughta's API a rig reaches.
//!
//! Cues get a `CueContext[T]` and probes a `ProbeContext[T]`, both with `Context[T]` and
//! `Context` as supertypes, for helpers. `T` is the store type. Members are typed fields of a
//! user type per role and `T`, so the static typechecker checks them; at runtime one value type
//! serves every role, and members are looked up by name.

use std::fmt;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

use allocative::Allocative;
use starlark::environment::FrozenModule;
use starlark::eval::{Arguments, Evaluator};
use starlark::starlark_simple_value;
use starlark::typing::Ty;
use starlark::values::list::ListRef;
use starlark::values::{
    FrozenValue, Heap, NoSerialize, OwnedFrozenValue, ProvidesStaticType, StarlarkPagablePanic,
    StarlarkValue, Value, starlark_value,
};

use crate::command::{self, CommandError, CommandErrorKind, CommandOutput, ProcessTracker};
use crate::rig::builder::{TIMEOUT_RULE, timeout_in_ms};
use crate::rig::rig_error;
use crate::rig::types::{TypeName, function, matches, user_type};
use crate::rig::verdict::{StarVerdict, TY_KIND};
use crate::verdict::VerdictKind;

/// `ctx.current_time`: a snapshot taken when the run starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeData {
    pub date_iso: String,
    pub hour_of_day: i64,
    pub day_of_week: i64,
    pub unix_time_in_ms: i64,
}

impl TimeData {
    /// The local time of a timestamp, as the OS reports it.
    pub fn local(at: jiff::Timestamp) -> TimeData {
        let zoned = at.to_zoned_datetime(jiff::tz::TimeZone::system());
        TimeData {
            date_iso: zoned.date().to_string(),
            hour_of_day: i64::from(zoned.hour()),
            day_of_week: i64::from(zoned.weekday().to_monday_one_offset()),
            unix_time_in_ms: at.as_millisecond(),
        }
    }
}

/// `ctx.previous_reading`.
#[derive(Debug, Clone)]
pub struct PreviousData {
    pub verdict_kind: VerdictKind,
    pub read_at: TimeData,
    pub last_passed_at: Option<TimeData>,
}

/// What a `Context` made by `create_context_for_rig` needs about another rig.
pub struct OtherRig {
    pub previous: Option<PreviousData>,
    pub store: Option<serde_json::Value>,
}

/// Looks up another rig for `create_context_for_rig`.
pub trait OtherRigs: Send + Sync {
    fn lookup(&self, name: &str) -> Result<OtherRig, String>;
}

/// The store copy a reading works on (G4).
#[derive(Debug, Default)]
pub struct StoreSlot {
    pub value: Option<serde_json::Value>,
    pub written: bool,
}

/// Shared by every `Context` of one reading.
pub struct ReadingEnv {
    pub project_root: PathBuf,
    pub now: TimeData,
    pub tracker: Arc<ProcessTracker>,
    pub minimal_env: Vec<(std::ffi::OsString, std::ffi::OsString)>,
    pub other_rigs: Option<Arc<dyn OtherRigs>>,
    /// Inside a drill: created contexts see no store and no previous reading.
    pub in_drill: bool,
    /// The run's shared fixtures; `None` where none run: drills, the drill gate of `oughta lock`
    /// and the creating functions of fixtures themselves.
    pub fixtures: Option<Arc<crate::rig::fixture::SharedFixtures>>,
    /// The tests outside the boundary the reading's probe ran, each once, in the order first run
    /// (`outside_tests`).
    pub outside_tests: Mutex<Vec<String>>,
}

pub struct CtxInner {
    /// What the context is for: `Cue`, `Probe` or `SharedFixture`, never `Any`. A context made
    /// with `create_context_for_rig` is for what its maker's is.
    pub role: ContextRole,
    pub ought_name: String,
    /// Where commands run and files are read: the project root or a `subject_root`.
    pub root: PathBuf,
    pub env: Arc<ReadingEnv>,
    /// The deadline of the cue, probe or drill it was made for, shared with the contexts made
    /// from it.
    pub deadline: Arc<Mutex<Instant>>,
    pub declared_env: Vec<(String, String)>,
    pub previous: Option<PreviousData>,
    pub store: Arc<Mutex<StoreSlot>>,
    /// `T` of `Context[T]`; `None` reads plain JSON values.
    pub store_ty: Option<Ty>,
    /// The rig's record types, to rebuild stored records with.
    pub store_records: Vec<OwnedFrozenValue>,
    pub writable: bool,
    /// The rigs this rig loaded, for the contexts `create_context_for_rig` makes.
    pub loaded: Arc<LoadedRigs>,
}

/// The rigs a rig loaded with `load("rig:NAME", ...)`, so a context made for one of them reads
/// and writes the store as that rig's own type, for its loaded functions.
#[derive(Default)]
pub struct LoadedRigs {
    pub rigs: Vec<(String, FrozenModule)>,
    /// The record types of every file the rig loaded, to rebuild stored records with.
    pub records: Vec<OwnedFrozenValue>,
    /// The files of `.oughta/shared/` the rig loaded, by path relative to the project root, to
    /// find the name a fixture is bound to.
    pub shared: Vec<(String, FrozenModule)>,
}

#[derive(ProvidesStaticType, NoSerialize, StarlarkPagablePanic, Allocative)]
pub struct Ctx {
    #[allocative(skip)]
    pub inner: Arc<CtxInner>,
}

starlark_simple_value!(Ctx);

impl fmt::Debug for Ctx {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Context({})", self.inner.ought_name)
    }
}
impl fmt::Display for Ctx {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Context({})", self.inner.ought_name)
    }
}

// ---- static types ----

pub static TY_TIME: LazyLock<Ty> = LazyLock::new(|| {
    user_type::<StarTime>(
        "Time",
        &[],
        vec![
            ("date_iso", Ty::string()),
            ("hour_of_day", Ty::int()),
            ("day_of_week", Ty::int()),
            ("unix_time_in_ms", Ty::int()),
        ],
    )
});
pub static TY_PREVIOUS: LazyLock<Ty> = LazyLock::new(|| {
    user_type::<StarPrevious>(
        "PreviousReading",
        &[],
        vec![
            ("verdict_kind", TY_KIND.clone()),
            ("read_at", TY_TIME.clone()),
            ("last_passed_at", Ty::union2(TY_TIME.clone(), Ty::none())),
        ],
    )
});
pub static TY_OUTPUT: LazyLock<Ty> = LazyLock::new(|| {
    user_type::<StarOutput>(
        "CommandOutput",
        &[],
        vec![
            ("exit_code", Ty::int()),
            ("standard_output", Ty::string()),
            ("standard_error", Ty::string()),
        ],
    )
});
pub static TY_CMD_ERROR: LazyLock<Ty> = LazyLock::new(|| {
    user_type::<StarCmdError>(
        "CommandError",
        &[],
        vec![("kind", Ty::string()), ("message", Ty::string())],
    )
});
pub static TY_FIXTURE_ERROR: LazyLock<Ty> = LazyLock::new(|| {
    user_type::<StarFixtureError>(
        "SharedFixtureError",
        &[],
        vec![("kind", Ty::string()), ("message", Ty::string())],
    )
});
fn result_ty(name: &str, supertypes: &[&Ty], value: Ty, error: Ty) -> Ty {
    user_type::<StarResult>(
        name,
        supertypes,
        vec![("is_ok", Ty::bool()), ("value", value), ("error", error)],
    )
}
/// `Result`: what `run_command`, `read_file`, `list_files`, `hash_files` and
/// `use_shared_fixture` return.
pub static TY_RESULT: LazyLock<Ty> = LazyLock::new(|| {
    result_ty(
        "Result",
        &[],
        Ty::any(),
        Ty::union2(TY_CMD_ERROR.clone(), TY_FIXTURE_ERROR.clone()),
    )
});
static TY_RESULT_OUTPUT: LazyLock<Ty> = LazyLock::new(|| {
    result_ty(
        "Result[CommandOutput]",
        &[&TY_RESULT],
        TY_OUTPUT.clone(),
        TY_CMD_ERROR.clone(),
    )
});
static TY_RESULT_STR: LazyLock<Ty> = LazyLock::new(|| {
    result_ty(
        "Result[str]",
        &[&TY_RESULT],
        Ty::string(),
        TY_CMD_ERROR.clone(),
    )
});
/// What `list_files` returns.
static TY_RESULT_LIST: LazyLock<Ty> = LazyLock::new(|| {
    result_ty(
        "Result[list[str]]",
        &[&TY_RESULT],
        Ty::list(Ty::string()),
        TY_CMD_ERROR.clone(),
    )
});
/// What `use_shared_fixture` returns: a frozen JSON value, or a `SharedFixtureError`.
static TY_RESULT_FIXTURE: LazyLock<Ty> = LazyLock::new(|| {
    result_ty(
        "Result[SharedFixture]",
        &[&TY_RESULT],
        Ty::any(),
        TY_FIXTURE_ERROR.clone(),
    )
});

/// The members a `SharedFixtureContext` has; every other context has them too.
fn fixture_members() -> Vec<(&'static str, Ty)> {
    let text_or_none = || Ty::union2(Ty::string(), Ty::none());
    vec![
        ("current_time", TY_TIME.clone()),
        (
            "run_command",
            function(
                vec![Ty::list(Ty::string())],
                vec![
                    ("timeout_in_ms", Ty::union2(Ty::int(), Ty::none())),
                    ("working_directory", text_or_none()),
                    ("standard_input", text_or_none()),
                ],
                TY_RESULT_OUTPUT.clone(),
            ),
        ),
        (
            "read_file",
            function(vec![Ty::string()], vec![], TY_RESULT_STR.clone()),
        ),
        (
            "list_files",
            function(vec![Ty::string()], vec![], TY_RESULT_LIST.clone()),
        ),
        (
            "hash_files",
            function(vec![Ty::list(Ty::string())], vec![], TY_RESULT_STR.clone()),
        ),
    ]
}

fn common_members() -> Vec<(&'static str, Ty)> {
    let mut members = fixture_members();
    members.extend([
        ("ought_name", Ty::string()),
        (
            "previous_reading",
            Ty::union2(TY_PREVIOUS.clone(), Ty::none()),
        ),
        (
            "create_context_for_rig",
            function(
                vec![Ty::string()],
                vec![("subject_root", Ty::union2(Ty::string(), Ty::none()))],
                // Any, so it passes to a loaded function whatever context type it declares.
                Ty::any(),
            ),
        ),
    ]);
    members
}

/// Which functions a context type is for. `Context` is for helpers: it accepts the context of
/// a cue or a probe and has only the members both have. A `SharedFixtureContext`, for the
/// function that creates a shared fixture's value, has fewer, no store and no supertype.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextRole {
    Any,
    Cue,
    Probe,
    SharedFixture,
}

impl ContextRole {
    /// Every role that may take a store type, `Any` first.
    pub const ALL: [ContextRole; 3] = [ContextRole::Any, ContextRole::Cue, ContextRole::Probe];

    /// Its name in rigs.
    pub fn type_name(self) -> &'static str {
        match self {
            ContextRole::Any => "Context",
            ContextRole::Cue => "CueContext",
            ContextRole::Probe => "ProbeContext",
            ContextRole::SharedFixture => "SharedFixtureContext",
        }
    }

    /// The type name with its store type, as written in an annotation.
    pub fn shown(self, store: Option<&Ty>) -> String {
        match store {
            Some(t) => format!("{}[{t}]", self.type_name()),
            None => self.type_name().to_string(),
        }
    }
}

/// The members of a context, by role and store type.
fn context_members(role: ContextRole, store: Option<&Ty>) -> Vec<(&'static str, Ty)> {
    if role == ContextRole::SharedFixture {
        return fixture_members();
    }
    let mut members = common_members();
    if role == ContextRole::Probe {
        members.push((
            "use_shared_fixture",
            function(
                vec![crate::rig::fixture::TY_SHARED_FIXTURE.clone()],
                vec![],
                TY_RESULT_FIXTURE.clone(),
            ),
        ));
    }
    if let Some(t) = store {
        members.push((
            "read_store",
            function(vec![], vec![], Ty::union2(t.clone(), Ty::none())),
        ));
        members.push(("write_store", function(vec![t.clone()], vec![], Ty::none())));
    }
    members
}

/// Every context type made so far, by role and store type, so the same role and `T` always give
/// the same type.
type ContextTypes = Vec<((ContextRole, Option<Ty>), Ty)>;
static CONTEXT_TYPES: LazyLock<Mutex<ContextTypes>> = LazyLock::new(|| Mutex::new(Vec::new()));

/// The type `Context`, `CueContext[T]`, `ProbeContext`, …: `Context[T]` and `Context` are
/// supertypes of every role's context, so a helper typed with them accepts any.
pub fn context_type(role: ContextRole, store: Option<&Ty>) -> Ty {
    let key = (role, store.cloned());
    if let Some((_, ty)) = CONTEXT_TYPES
        .lock()
        .unwrap()
        .iter()
        .find(|(k, _)| *k == key)
    {
        return ty.clone();
    }
    let mut supertypes = Vec::new();
    if role == ContextRole::SharedFixture {
        // Not a `Context`: it lacks most of their members.
    } else if role != ContextRole::Any || store.is_some() {
        supertypes.push(context_type(ContextRole::Any, None));
    }
    if role != ContextRole::Any && store.is_some() {
        supertypes.push(context_type(ContextRole::Any, store));
        supertypes.push(context_type(role, None));
    }
    let ty = user_type::<Ctx>(
        &role.shown(store),
        &supertypes.iter().collect::<Vec<_>>(),
        context_members(role, store),
    );
    let mut types = CONTEXT_TYPES.lock().unwrap();
    if let Some((_, existing)) = types.iter().find(|(k, _)| *k == key) {
        return existing.clone();
    }
    types.push((key, ty.clone()));
    ty
}

/// `Context`: accepts the context of any role, without store members.
pub static TY_CONTEXT: LazyLock<Ty> = LazyLock::new(|| context_type(ContextRole::Any, None));

/// For a parameter typed with a context type: its role and store type (`None` without one).
/// Anything else: `None`.
pub fn context_of_param(param_ty: &Ty) -> Option<(ContextRole, Option<Ty>)> {
    CONTEXT_TYPES
        .lock()
        .unwrap()
        .iter()
        .find(|(_, ty)| ty == param_ty)
        .map(|(key, _)| key.clone())
}

// ---- the globals `Context`, `CueContext` and `ProbeContext` ----

#[derive(Debug, ProvidesStaticType, NoSerialize, StarlarkPagablePanic, Allocative)]
pub struct ContextNamespace(#[allocative(skip)] pub ContextRole);
starlark_simple_value!(ContextNamespace);

impl fmt::Display for ContextNamespace {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self.0.type_name())
    }
}

#[starlark_value(type = "type")]
impl<'v> StarlarkValue<'v> for ContextNamespace {
    fn eval_type(&self) -> Option<Ty> {
        Some(context_type(self.0, None))
    }

    fn at(&self, index: Value<'v>, heap: Heap<'v>) -> starlark::Result<Value<'v>> {
        let Some(t) = crate::rig::types::ty_of_type_value(index, heap) else {
            return Err(rig_error(&format!(
                "{}[...] takes the store's type, not `{index}`",
                self.0.type_name()
            )));
        };
        Ok(heap.alloc(ContextOf(self.0, t)))
    }
}

/// The value of the type expression `Context[T]`, `CueContext[T]` or `ProbeContext[T]`.
#[derive(Debug, ProvidesStaticType, NoSerialize, StarlarkPagablePanic, Allocative)]
pub struct ContextOf(#[allocative(skip)] ContextRole, #[allocative(skip)] Ty);
starlark_simple_value!(ContextOf);

impl fmt::Display for ContextOf {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.0.shown(Some(&self.1)))
    }
}

#[starlark_value(type = "type")]
impl<'v> StarlarkValue<'v> for ContextOf {
    fn eval_type(&self) -> Option<Ty> {
        Some(context_type(self.0, Some(&self.1)))
    }
}

/// Global names usable as types in annotations.
pub fn type_names() -> Vec<TypeName> {
    vec![
        TypeName {
            name: "Time",
            ty: || TY_TIME.clone(),
        },
        TypeName {
            name: "PreviousReading",
            ty: || TY_PREVIOUS.clone(),
        },
        TypeName {
            name: "CommandOutput",
            ty: || TY_OUTPUT.clone(),
        },
        TypeName {
            name: "CommandError",
            ty: || TY_CMD_ERROR.clone(),
        },
        TypeName {
            name: "Result",
            ty: || TY_RESULT.clone(),
        },
        TypeName {
            name: "SharedFixtureError",
            ty: || TY_FIXTURE_ERROR.clone(),
        },
        TypeName {
            name: "SharedFixtureContext",
            ty: || context_type(ContextRole::SharedFixture, None),
        },
        TypeName {
            name: "VerdictKind",
            ty: || TY_KIND.clone(),
        },
    ]
}

// ---- Context at runtime ----

/// A method of a context.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Member {
    ReadStore,
    WriteStore,
    RunCommand,
    ReadFile,
    ListFiles,
    HashFiles,
    CreateContextForRig,
    UseSharedFixture,
}

impl Member {
    #[cfg(all(test, rigs))]
    pub(super) const ALL: [Member; 8] = [
        Member::ReadStore,
        Member::WriteStore,
        Member::RunCommand,
        Member::ReadFile,
        Member::ListFiles,
        Member::HashFiles,
        Member::CreateContextForRig,
        Member::UseSharedFixture,
    ];

    pub(super) fn name(self) -> &'static str {
        match self {
            Member::ReadStore => "read_store",
            Member::WriteStore => "write_store",
            Member::RunCommand => "run_command",
            Member::ReadFile => "read_file",
            Member::ListFiles => "list_files",
            Member::HashFiles => "hash_files",
            Member::CreateContextForRig => "create_context_for_rig",
            Member::UseSharedFixture => "use_shared_fixture",
        }
    }

    /// Its parameters' names, and how many of them, first, are required.
    pub(super) fn parameters(self) -> (&'static [&'static str], usize) {
        match self {
            Member::ReadStore => (&[], 0),
            Member::WriteStore => (&["value"], 1),
            Member::RunCommand => (
                &[
                    "arguments",
                    "timeout_in_ms",
                    "working_directory",
                    "standard_input",
                ],
                1,
            ),
            Member::ReadFile | Member::ListFiles => (&["path"], 1),
            Member::HashFiles => (&["paths"], 1),
            Member::CreateContextForRig => (&["name", "subject_root"], 1),
            Member::UseSharedFixture => (&["fixture"], 1),
        }
    }
}

/// The members a context of `role` has at runtime, as its type has them.
fn member_names(role: ContextRole) -> Vec<&'static str> {
    let mut names = vec![
        "current_time",
        "run_command",
        "read_file",
        "list_files",
        "hash_files",
    ];
    if role != ContextRole::SharedFixture {
        names.extend([
            "ought_name",
            "previous_reading",
            "create_context_for_rig",
            "read_store",
            "write_store",
        ]);
    }
    if role == ContextRole::Probe {
        names.push("use_shared_fixture");
    }
    names
}

#[starlark_value(type = "Context")]
impl<'v> StarlarkValue<'v> for Ctx {
    fn typechecker_ty(&self) -> Option<Ty> {
        Some(match self.inner.role {
            ContextRole::SharedFixture => context_type(ContextRole::SharedFixture, None),
            _ => TY_CONTEXT.clone(),
        })
    }

    fn get_attr(&self, attribute: &str, heap: Heap<'v>) -> Option<Value<'v>> {
        let i = &self.inner;
        if !member_names(i.role).contains(&attribute) {
            return None;
        }
        let member = match attribute {
            "ought_name" => return Some(heap.alloc(i.ought_name.as_str())),
            "current_time" => return Some(heap.alloc(StarTime(i.env.now.clone()))),
            "previous_reading" => {
                return Some(match &i.previous {
                    Some(p) => heap.alloc(StarPrevious(p.clone())),
                    None => Value::new_none(),
                });
            }
            "read_store" => Member::ReadStore,
            "write_store" => Member::WriteStore,
            "run_command" => Member::RunCommand,
            "read_file" => Member::ReadFile,
            "list_files" => Member::ListFiles,
            "hash_files" => Member::HashFiles,
            "create_context_for_rig" => Member::CreateContextForRig,
            "use_shared_fixture" => Member::UseSharedFixture,
            _ => return None,
        };
        Some(heap.alloc(CtxMethod {
            inner: i.clone(),
            member,
        }))
    }

    fn dir_attr(&self) -> Vec<String> {
        member_names(self.inner.role)
            .into_iter()
            .map(String::from)
            .collect()
    }
}

#[derive(ProvidesStaticType, NoSerialize, StarlarkPagablePanic, Allocative)]
struct CtxMethod {
    #[allocative(skip)]
    inner: Arc<CtxInner>,
    #[allocative(skip)]
    member: Member,
}
starlark_simple_value!(CtxMethod);

impl fmt::Debug for CtxMethod {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "ctx.{}", self.member.name())
    }
}
impl fmt::Display for CtxMethod {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "ctx.{}", self.member.name())
    }
}

/// Positional then named arguments, checked against `names` (required first). The required
/// ones are position-only, as the typechecker has them.
fn unpack<'v>(
    args: &Arguments<'v, '_>,
    heap: Heap<'v>,
    what: &str,
    names: &[&str],
    required: usize,
) -> starlark::Result<Vec<Option<Value<'v>>>> {
    let mut out: Vec<Option<Value<'v>>> = vec![None; names.len()];
    let positional: Vec<Value<'v>> = args.positions(heap)?.collect();
    if positional.len() > names.len() {
        return Err(rig_error(&format!(
            "{what} takes at most {} argument{}",
            names.len(),
            if names.len() == 1 { "" } else { "s" }
        )));
    }
    for (n, v) in positional.into_iter().enumerate() {
        out[n] = Some(v);
    }
    for (k, v) in args.names_map()? {
        let Some(n) = names.iter().position(|x| *x == k.as_str()) else {
            return Err(rig_error(&format!(
                "{what} has no parameter `{}`",
                k.as_str()
            )));
        };
        if n < required {
            return Err(rig_error(&format!(
                "{what} takes `{}` by position, not by name",
                names[n]
            )));
        }
        if out[n].is_some() {
            return Err(rig_error(&format!("{what} got `{}` twice", names[n])));
        }
        out[n] = Some(v);
    }
    for n in 0..required {
        if out[n].is_none() {
            return Err(rig_error(&format!("{what} needs `{}`", names[n])));
        }
    }
    Ok(out)
}

#[starlark_value(type = "function")]
impl<'v> StarlarkValue<'v> for CtxMethod {
    fn invoke(
        &self,
        _me: Value<'v>,
        args: &Arguments<'v, '_>,
        eval: &mut Evaluator<'v, '_, '_>,
    ) -> starlark::Result<Value<'v>> {
        let heap = eval.heap();
        let i = &self.inner;
        let what = format!("ctx.{}", self.member.name());
        let (names, required) = self.member.parameters();
        let a = unpack(args, heap, &what, names, required)?;
        match self.member {
            Member::ReadStore => read_store(i, eval),
            Member::WriteStore => {
                write_store(i, a[0].unwrap(), eval)?;
                Ok(Value::new_none())
            }
            Member::RunCommand => {
                let arguments = string_list(a[0].unwrap(), &what)?;
                let timeout = match a[1] {
                    None => None,
                    Some(v) if v.is_none() => None,
                    Some(v) => match timeout_in_ms(v.unpack_i32()) {
                        Some(ms) => Some(Duration::from_millis(ms)),
                        None => {
                            return Err(rig_error(&format!("{what}: {TIMEOUT_RULE}")));
                        }
                    },
                };
                let text = |n: usize, name: &str| match a[n] {
                    Some(v) if !v.is_none() => v
                        .unpack_str()
                        .map(Some)
                        .ok_or_else(|| rig_error(&format!("{what}: {name} must be a string"))),
                    _ => Ok(None),
                };
                let working_directory = text(2, "working_directory")?
                    .map(|path| relative_path(path, "ctx.run_command takes a working_directory"))
                    .transpose()?;
                let standard_input = text(3, "standard_input")?;
                let result = run_command(i, &arguments, timeout, working_directory, standard_input);
                Ok(heap.alloc(StarResult(
                    result
                        .map(ResultValue::Output)
                        .map_err(ResultError::Command),
                )))
            }
            Member::ReadFile => {
                let Some(path) = a[0].unwrap().unpack_str() else {
                    return Err(rig_error("ctx.read_file takes a path string"));
                };
                let result = read_file(&i.root, path)?;
                Ok(heap.alloc(StarResult(
                    result.map(ResultValue::Text).map_err(ResultError::Command),
                )))
            }
            Member::ListFiles => {
                let Some(path) = a[0].unwrap().unpack_str() else {
                    return Err(rig_error("ctx.list_files takes a path string"));
                };
                let result = list_files(&i.root, path)?;
                Ok(heap.alloc(StarResult(
                    result.map(ResultValue::Paths).map_err(ResultError::Command),
                )))
            }
            Member::HashFiles => {
                let paths = string_list(a[0].unwrap(), &what)?;
                let result = hash_files(i, &paths)?;
                Ok(heap.alloc(StarResult(
                    result.map(ResultValue::Text).map_err(ResultError::Command),
                )))
            }
            Member::CreateContextForRig => {
                let Some(name) = a[0].unwrap().unpack_str() else {
                    return Err(rig_error("ctx.create_context_for_rig takes an ought name"));
                };
                let subject_root = match a[1] {
                    Some(v) if !v.is_none() => {
                        let Some(s) = v.unpack_str() else {
                            return Err(rig_error("subject_root must be a string"));
                        };
                        let p = PathBuf::from(s);
                        if !p.is_absolute() {
                            return Err(rig_error("subject_root must be an absolute path"));
                        }
                        Some(p)
                    }
                    _ => None,
                };
                let ctx = create_context_for_rig(i, name, subject_root, eval)?;
                Ok(heap.alloc(Ctx {
                    inner: Arc::new(ctx),
                }))
            }
            Member::UseSharedFixture => {
                let result = crate::rig::fixture::use_shared_fixture(i, a[0].unwrap(), eval)?;
                Ok(heap.alloc(StarResult(result)))
            }
        }
    }
}

fn string_list<'v>(v: Value<'v>, what: &str) -> starlark::Result<Vec<String>> {
    let Some(list) = ListRef::from_value(v) else {
        return Err(rig_error(&format!("{what} takes a list of strings")));
    };
    list.iter()
        .map(|x| {
            x.unpack_str()
                .map(str::to_string)
                .ok_or_else(|| rig_error(&format!("{what}: every argument must be a string")))
        })
        .collect()
}

/// A frozen value from another module, usable in `eval`'s heap.
pub fn frozen_in<'v>(owned: &OwnedFrozenValue, eval: &Evaluator<'v, '_, '_>) -> Value<'v> {
    // SAFETY: `owned_frozen_value` makes the evaluator's frozen heap keep `owned`'s heap
    // alive, and that heap outlives every value of this evaluation.
    unsafe { owned.owned_frozen_value(eval.frozen_heap()) }.to_value()
}

fn read_store<'v>(i: &CtxInner, eval: &mut Evaluator<'v, '_, '_>) -> starlark::Result<Value<'v>> {
    let json = i.store.lock().unwrap().value.clone();
    Ok(match json {
        Some(json) => read_back(i, &json, eval),
        None => Value::new_none(),
    })
}

/// What `ctx.read_store()` gives for the stored `json`: a value of the store's type, or None.
fn read_back<'v>(
    i: &CtxInner,
    json: &serde_json::Value,
    eval: &mut Evaluator<'v, '_, '_>,
) -> Value<'v> {
    let records: Vec<Value<'v>> = i.store_records.iter().map(|r| frozen_in(r, eval)).collect();
    let mut budget = REBUILD_BUDGET;
    let found = rebuild(json, i.store_ty.as_ref(), &records, eval, &mut budget);
    found.into_iter().next().unwrap_or_else(Value::new_none)
}

/// How many record constructions rebuilding one stored value may retry with other choices for
/// its fields. The first try for each object and record type is free, and so is a retry the
/// constructor's error points to: each rules out one choice of one field for good, so they grow
/// only with the value, while blind retries can grow with every combination of the choices.
const REBUILD_BUDGET: usize = 10_000;

/// The field a record constructor refused a value for: its type check ends its error with
/// "for argument `NAME`".
fn refused_field(e: &starlark::Error) -> Option<String> {
    let message = e.without_diagnostic().to_string();
    let (_, name) = message.trim_end().rsplit_once("for argument `")?;
    Some(name.strip_suffix('`')?.to_string())
}

/// The values a stored JSON value can stand for, records of the rig's record types first, then
/// plain values; only those of type `ty` when it's known. JSON doesn't say which record an
/// object was, so each is tried; a record's constructor checks its own fields.
fn rebuild<'v>(
    json: &serde_json::Value,
    ty: Option<&Ty>,
    records: &[Value<'v>],
    eval: &mut Evaluator<'v, '_, '_>,
    budget: &mut usize,
) -> Vec<Value<'v>> {
    use starlark::typing::TyBasic;
    use starlark::values::dict::AllocDict;
    use starlark::values::list::AllocList;
    let heap = eval.heap();
    // The element type of a list or the value type of a dict `ty` allows.
    let inner = |list: bool| -> Option<Ty> {
        ty?.iter_union().iter().find_map(|b| match b {
            TyBasic::List(e) if list => Some((**e).clone()),
            TyBasic::Dict(_, v) if !list => Some((**v).clone()),
            _ => None,
        })
    };
    // The n-th choice of every part (or its last), so a list or dict holds one kind of value.
    let uniform = |parts: &[Vec<Value<'v>>]| -> Vec<Vec<Value<'v>>> {
        let most = parts.iter().map(Vec::len).max().unwrap_or(1).max(1);
        (0..most)
            .filter_map(|n| {
                parts
                    .iter()
                    .map(|c| c.get(n).or(c.last()).copied())
                    .collect::<Option<Vec<_>>>()
            })
            .collect()
    };
    let mut found = Vec::new();
    match json {
        serde_json::Value::Array(items) => {
            let elem = inner(true);
            let parts: Vec<Vec<Value<'v>>> = items
                .iter()
                .map(|x| rebuild(x, elem.as_ref(), records, eval, budget))
                .collect();
            for values in uniform(&parts) {
                found.push(heap.alloc(AllocList(values)));
            }
        }
        serde_json::Value::Object(fields) => {
            let parts: Vec<Vec<Value<'v>>> = fields
                .values()
                .map(|x| rebuild(x, None, records, eval, budget))
                .collect();
            for &record in records {
                // Fields are checked one by one, so the next choice for the field the
                // constructor refused, until one constructs; else every combination of the
                // fields' choices.
                let mut at = vec![0usize; parts.len()];
                let mut free = true;
                let mut blind = false;
                while (free || *budget > 0) && parts.iter().all(|c| !c.is_empty()) {
                    if !std::mem::take(&mut free) {
                        *budget -= 1;
                    }
                    let named: Vec<(&str, Value<'v>)> = fields
                        .keys()
                        .zip(&parts)
                        .zip(&at)
                        .map(|((k, c), &n)| (k.as_str(), c[n]))
                        .collect();
                    let refused = match eval.eval_function(record, &[], &named) {
                        Ok(v) => {
                            found.push(v);
                            break;
                        }
                        Err(e) => refused_field(&e)
                            .and_then(|name| fields.keys().position(|k| *k == name)),
                    };
                    if let Some(f) = refused {
                        if at[f] + 1 < parts[f].len() {
                            at[f] += 1;
                            free = true;
                            continue;
                        }
                        if !blind {
                            break; // every choice for that field was refused
                        }
                    }
                    blind = true;
                    let Some(next) = (0..at.len()).find(|&f| at[f] + 1 < parts[f].len()) else {
                        break;
                    };
                    at[next] += 1;
                    at[..next].iter_mut().for_each(|n| *n = 0);
                }
            }
            let value_ty = inner(false);
            let parts: Vec<Vec<Value<'v>>> = match &value_ty {
                Some(v) => fields
                    .values()
                    .map(|x| rebuild(x, Some(v), records, eval, budget))
                    .collect(),
                None => parts,
            };
            for values in uniform(&parts) {
                found.push(heap.alloc(AllocDict(fields.keys().map(String::as_str).zip(values))));
            }
        }
        // An int beyond 64 bits, which Starlark's JSON would make a float.
        serde_json::Value::Number(n)
            if n.as_i64().is_none()
                && n.as_u64().is_none()
                && n.to_string()
                    .trim_start_matches('-')
                    .bytes()
                    .all(|b| b.is_ascii_digit()) =>
        {
            let int = super::GLOBALS
                .iter()
                .find(|(name, _)| *name == "int")
                .map(|(_, f)| f.to_value())
                .expect("int is a global");
            let text = heap.alloc(n.to_string());
            found.extend(eval.eval_function(int, &[text], &[]).ok());
        }
        scalar => found.push(heap.alloc(scalar.clone())),
    }
    if let Some(t) = ty {
        found.retain(|v| matches(t, *v, heap));
    }
    found
}

/// How deep a stored value may nest. Turning a deeper one into JSON could overflow the stack, and
/// reading JSON back stops at 128 levels.
pub(crate) const MAX_STORE_NESTING: usize = 100;

/// Whether `value` nests lists, tuples, dicts and records more than `limit` deep, without
/// recursing; a value holding itself does.
pub(crate) fn nests_deeper<'v>(value: Value<'v>, limit: usize, heap: Heap<'v>) -> bool {
    use starlark::values::dict::DictRef;
    use starlark::values::tuple::TupleRef;
    // The deepest level each container was reached at; it's looked into again only if deeper.
    let mut seen = std::collections::HashMap::new();
    let mut stack = vec![(value, 1usize)];
    while let Some((v, depth)) = stack.pop() {
        let children: Vec<Value<'v>> = if let Some(l) = ListRef::from_value(v) {
            l.iter().collect()
        } else if let Some(t) = TupleRef::from_value(v) {
            t.iter().collect()
        } else if let Some(d) = DictRef::from_value(v) {
            d.iter().flat_map(|(k, x)| [k, x]).collect()
        } else if v.get_type() == "record" {
            v.dir_attr()
                .iter()
                .filter_map(|a| v.get_attr(a, heap).ok().flatten())
                .collect()
        } else {
            continue;
        };
        if depth > limit {
            return true;
        }
        if seen.get(&v.identity()).is_some_and(|&d| d >= depth) {
            continue;
        }
        seen.insert(v.identity(), depth);
        stack.extend(children.into_iter().map(|c| (c, depth + 1)));
    }
    false
}

/// The first part of `value` that reads back from JSON as something else in `back`, by its type
/// and place, as in "a tuple at `["pair"][1]` would read back as a list". Neither value is
/// printed: either can be large.
pub(crate) fn read_back_difference<'v>(
    value: Value<'v>,
    back: Value<'v>,
    heap: Heap<'v>,
) -> String {
    let mut path = String::new();
    first_difference(value, back, heap, &mut path)
        .unwrap_or_else(|| "it would read back as another value".into())
}

/// A value's type as the difference names it: "a tuple", "an int", "a record[Pair]", "None".
fn type_described(v: Value) -> String {
    match v.get_type() {
        "NoneType" => "None".into(),
        "int" => "an int".into(),
        // A record shows as `record[NAME](FIELDS)`: its type is the part before the fields.
        "record" => {
            let shown = v.to_string();
            format!("a {}", shown.split('(').next().unwrap_or("record"))
        }
        other => format!("a {other}"),
    }
}

fn first_difference<'v>(
    value: Value<'v>,
    back: Value<'v>,
    heap: Heap<'v>,
    path: &mut String,
) -> Option<String> {
    use starlark::values::dict::DictRef;
    let place = |path: &str| {
        if path.is_empty() {
            "the top level".to_string()
        } else {
            format!("`{path}`")
        }
    };
    let differs = |path: &str| {
        Some(format!(
            "{} at {} would read back as {}",
            type_described(value),
            place(path),
            type_described(back)
        ))
    };
    if value.get_type() != back.get_type() {
        return differs(path);
    }
    let start = path.len();
    let inside = |path: &mut String, step: String, x: Value<'v>, y: Value<'v>| {
        path.push_str(&step);
        let found = first_difference(x, y, heap, path);
        path.truncate(start);
        found
    };
    if let (Some(l), Some(b)) = (ListRef::from_value(value), ListRef::from_value(back)) {
        for (n, (x, y)) in l.iter().zip(b.iter()).enumerate() {
            if let Some(found) = inside(path, format!("[{n}]"), x, y) {
                return Some(found);
            }
        }
    } else if let (Some(d), Some(b)) = (DictRef::from_value(value), DictRef::from_value(back)) {
        for (k, x) in d.iter() {
            let Some(key) = k.unpack_str() else {
                return Some(format!(
                    "a dict at {} has {} key, and JSON keys are text",
                    place(path),
                    type_described(k)
                ));
            };
            let Some(y) = b.get_str(key) else {
                return differs(path);
            };
            if let Some(found) = inside(path, format!("[{key:?}]"), x, y) {
                return Some(found);
            }
        }
    } else if value.get_type() == "record" {
        for attr in value.dir_attr() {
            let x = value.get_attr(&attr, heap).ok().flatten();
            let y = back.get_attr(&attr, heap).ok().flatten();
            if let (Some(x), Some(y)) = (x, y)
                && let Some(found) = inside(path, format!(".{attr}"), x, y)
            {
                return Some(found);
            }
        }
    }
    // Same type and parts: the value itself differs, a NaN or a record of another type.
    if !value.equals(back).unwrap_or(false) {
        return differs(path);
    }
    None
}

fn write_store<'v>(
    i: &CtxInner,
    value: Value<'v>,
    eval: &mut Evaluator<'v, '_, '_>,
) -> starlark::Result<()> {
    // First, so that a value too deep to print is never printed.
    if nests_deeper(value, MAX_STORE_NESTING, eval.heap()) {
        return Err(rig_error(&format!(
            "ctx.write_store: the value nests more than {MAX_STORE_NESTING} levels deep (lists, tuples, dicts and records); the store keeps at most {MAX_STORE_NESTING}"
        )));
    }
    if let Some(t) = &i.store_ty
        && !matches(t, value, eval.heap())
    {
        return Err(rig_error(&format!(
            "ctx.write_store takes the store's type {t}, not `{value}`"
        )));
    }
    let text = value
        .to_json()
        .map_err(|e| rig_error(&format!("the store must be JSON-compatible: {e}")))?;
    let json: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| rig_error(&e.to_string()))?;
    // JSON has no tuples, no other dict keys than strings and no record names.
    let back = read_back(i, &json, eval);
    if !value.equals(back)? {
        return Err(rig_error(&format!(
            "the store must be JSON-compatible: {}; the store keeps only what JSON holds: records, str, int, float, bool, None, lists and dicts with str keys",
            read_back_difference(value, back, eval.heap())
        )));
    }
    if i.writable {
        let mut slot = i.store.lock().unwrap();
        slot.value = Some(json);
        slot.written = true;
    }
    Ok(())
}

pub fn run_command(
    i: &CtxInner,
    arguments: &[String],
    timeout: Option<Duration>,
    working_directory: Option<&Path>,
    standard_input: Option<&str>,
) -> Result<CommandOutput, CommandError> {
    let left = i
        .deadline
        .lock()
        .unwrap()
        .saturating_duration_since(Instant::now());
    let capped = timeout.is_none_or(|t| t >= left);
    let timeout = timeout.map_or(left, |t| t.min(left));
    if timeout.is_zero() {
        return Err(CommandError {
            kind: CommandErrorKind::TimedOut,
            message: "no time left to run a command".into(),
        });
    }
    let cwd = match working_directory {
        None => i.root.clone(),
        Some(folder) => {
            let shown = folder.display();
            let cwd = i.root.join(folder);
            match std::fs::metadata(&cwd) {
                Ok(m) if m.is_dir() => cwd,
                Ok(_) => {
                    return Err(CommandError {
                        kind: CommandErrorKind::CouldNotStart,
                        message: format!("working directory `{shown}` is not a folder"),
                    });
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    return Err(CommandError {
                        kind: CommandErrorKind::NotFound,
                        message: format!("working directory `{shown}` not found"),
                    });
                }
                Err(e) => {
                    return Err(CommandError {
                        kind: CommandErrorKind::CouldNotStart,
                        message: format!("couldn't read working directory `{shown}`: {e}"),
                    });
                }
            }
        }
    };
    note_outside_tests(i, arguments, &cwd);
    let mut env = i.env.minimal_env.clone();
    env.extend(i.declared_env.iter().map(|(k, v)| (k.into(), v.into())));
    let result = command::run(
        &command::CommandSpec {
            arguments,
            root: &i.root,
            cwd: &cwd,
            env: &env,
            timeout,
            project_root: &i.env.project_root,
            standard_input: standard_input.map(str::as_bytes),
        },
        &i.env.tracker,
    );
    if capped && matches!(&result, Err(e) if e.kind == CommandErrorKind::TimedOut) {
        // Cut off by the function's own limit, so the function is out of time too: never let it
        // go on to return a verdict because the wait ended a moment before the deadline.
        let deadline = *i.deadline.lock().unwrap();
        std::thread::sleep(deadline.saturating_duration_since(Instant::now()));
    }
    result
}

/// Records the tests outside the boundary a reading's probe runs at the project root, and the
/// test files a shared fixture runs, for the probes that use it (`attribute_outside_tests`). A
/// cue's, a drill probe's and those run in a copy given as `subject_root` don't count.
fn note_outside_tests(i: &CtxInner, arguments: &[String], cwd: &Path) {
    if i.env.in_drill || i.root != i.env.project_root {
        return;
    }
    let found = match i.role {
        ContextRole::Probe => crate::rig::outside_tests::found(
            arguments,
            &i.env.project_root,
            cwd,
            &rigs_in_boundary(i),
            true,
        ),
        // Only files: this run doesn't know yet which rigs' boundaries they're outside.
        ContextRole::SharedFixture => {
            crate::rig::outside_tests::found(arguments, &i.env.project_root, cwd, &[], false)
        }
        _ => return,
    };
    add_outside_tests(i, found);
}

/// The rig of `i` and the rigs it loads, whose folders are in its boundary.
fn rigs_in_boundary(i: &CtxInner) -> Vec<&str> {
    std::iter::once(i.ought_name.as_str())
        .chain(i.loaded.rigs.iter().map(|(name, _)| name.as_str()))
        .collect()
}

fn add_outside_tests(i: &CtxInner, tests: Vec<String>) {
    let mut noted = i.env.outside_tests.lock().unwrap();
    for test in tests {
        if !noted.contains(&test) {
            noted.push(test);
        }
    }
}

/// Records, for a reading whose probe used a shared fixture, the test files the fixture ran
/// outside the probe's rig's boundary.
pub fn attribute_outside_tests(i: &CtxInner, fixture_tests: &[String]) {
    if i.role != ContextRole::Probe || i.env.in_drill || i.root != i.env.project_root {
        return;
    }
    let rigs = rigs_in_boundary(i);
    let outside = fixture_tests
        .iter()
        .filter(|t| !crate::rig::outside_tests::in_rig_folders(t, &rigs))
        .cloned()
        .collect();
    add_outside_tests(i, outside);
}

/// The most `ctx.read_file` reads: a bigger file is an error, never a truncated read, and an
/// endless one (`/dev/zero`) can't exhaust memory (G9).
const READ_FILE_LIMIT: u64 = 16 * 1024 * 1024;

/// The bytes of `path`, or `None` if it holds more than [`READ_FILE_LIMIT`].
fn read_capped(path: &Path) -> std::io::Result<Option<Vec<u8>>> {
    use std::io::Read;
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take(READ_FILE_LIMIT + 1)
        .read_to_end(&mut bytes)?;
    Ok((bytes.len() as u64 <= READ_FILE_LIMIT).then_some(bytes))
}

/// `path` as a relative path that stays under the root; `..` and absolute paths are programming
/// bugs, an error saying that `takes` (as in "ctx.read_file takes a path").
fn relative_path<'a>(path: &'a str, takes: &str) -> starlark::Result<&'a Path> {
    let p = Path::new(path);
    if p.is_absolute()
        || p.components().any(|c| {
            matches!(
                c,
                Component::ParentDir | Component::Prefix(_) | Component::RootDir
            )
        })
    {
        return Err(rig_error(&format!(
            "{takes} relative to the project root, without `..`: `{path}`"
        )));
    }
    Ok(p)
}

/// Reads a text file relative to `root`.
pub fn read_file(root: &Path, path: &str) -> starlark::Result<Result<String, CommandError>> {
    let p = relative_path(path, "ctx.read_file takes a path")?;
    Ok(match read_capped(&root.join(p)) {
        Ok(None) => Err(CommandError {
            kind: CommandErrorKind::CouldNotStart,
            message: format!("{path} is larger than 16 MiB"),
        }),
        Ok(Some(bytes)) => match String::from_utf8(bytes) {
            Ok(text) => Ok(text),
            Err(_) => Err(CommandError {
                kind: CommandErrorKind::CouldNotStart,
                message: format!("{path} is not UTF-8 text"),
            }),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err(not_found(path)),
        Err(e) => Err(CommandError {
            kind: CommandErrorKind::CouldNotStart,
            message: format!("couldn't read {path}: {e}"),
        }),
    })
}

fn not_found(path: &str) -> CommandError {
    CommandError {
        kind: CommandErrorKind::NotFound,
        message: format!("{path} not found"),
    }
}

/// `ctx.list_files`: the files under `path`, relative to `root`.
pub fn list_files(root: &Path, path: &str) -> starlark::Result<Result<Vec<String>, CommandError>> {
    let p = relative_path(path, "ctx.list_files takes a path")?;
    let ignores = crate::hash::Ignores::new(root);
    Ok(match crate::hash::project_files(root, &ignores, p) {
        Some(files) => Ok(files.into_iter().map(|f| f.rel).collect()),
        None => Err(not_found(path)),
    })
}

/// `ctx.hash_files`: one digest of the files `list_files` gives for any of `paths`, within the
/// function's time.
fn hash_files(i: &CtxInner, paths: &[String]) -> starlark::Result<Result<String, CommandError>> {
    let checked = paths
        .iter()
        .map(|path| relative_path(path, "ctx.hash_files takes paths"))
        .collect::<starlark::Result<Vec<_>>>()?;
    let ignores = crate::hash::Ignores::new(&i.root);
    let mut files = std::collections::BTreeMap::new();
    for (path, p) in paths.iter().zip(checked) {
        let Some(found) = crate::hash::project_files(&i.root, &ignores, p) else {
            return Ok(Err(not_found(path)));
        };
        files.extend(found.into_iter().map(|f| (f.rel.clone(), f)));
    }
    let files: Vec<_> = files.into_values().collect();
    let deadline = *i.deadline.lock().unwrap();
    Ok(
        crate::hash::hash_contents(&files, deadline).map_err(|e| match e {
            crate::hash::ContentError::Unreadable(rel, e) => CommandError {
                kind: CommandErrorKind::CouldNotStart,
                message: format!("couldn't read {rel}: {e}"),
            },
            crate::hash::ContentError::OutOfTime => CommandError {
                kind: CommandErrorKind::TimedOut,
                message: "no time left to hash the files".into(),
            },
        }),
    )
}

fn create_context_for_rig<'v>(
    i: &CtxInner,
    name: &str,
    subject_root: Option<PathBuf>,
    eval: &mut Evaluator<'v, '_, '_>,
) -> starlark::Result<CtxInner> {
    let Some(others) = &i.env.other_rigs else {
        return Err(rig_error("ctx.create_context_for_rig isn't available here"));
    };
    // Working out the other ought's drift is oughta's work, not the rig's, so it doesn't count
    // toward the rig's time: it's the same whether or not it was worked out before (G3). Its own
    // load limit and watch apply meanwhile.
    let started = Instant::now();
    let held = *i.deadline.lock().unwrap();
    *i.deadline.lock().unwrap() = held.max(started + super::DRILL_TIMEOUT + super::STUCK_GRACE);
    let other = others.lookup(name);
    *i.deadline.lock().unwrap() = held + started.elapsed();
    let other = other.map_err(|e| rig_error(&e))?;
    let (previous, store) = if i.env.in_drill {
        (None, None)
    } else {
        (other.previous, other.store)
    };
    // Loaded, its functions declare its store type; otherwise the store reads as plain JSON.
    let (store_ty, store_records) = match i.loaded.rigs.iter().find(|(n, _)| n == name) {
        Some((_, module)) => (
            super::store_type_of_loaded(module, eval).map_err(|e| rig_error(&e))?,
            i.loaded.records.clone(),
        ),
        None => (None, Vec::new()),
    };
    Ok(CtxInner {
        role: i.role,
        ought_name: name.to_string(),
        root: subject_root.unwrap_or_else(|| i.env.project_root.clone()),
        env: i.env.clone(),
        deadline: i.deadline.clone(),
        declared_env: Vec::new(),
        previous,
        store: Arc::new(Mutex::new(StoreSlot {
            value: store,
            written: false,
        })),
        store_ty,
        store_records,
        writable: false,
        loaded: i.loaded.clone(),
    })
}

// ---- small value types ----

macro_rules! simple_display {
    ($t:ty, $name:expr) => {
        impl fmt::Display for $t {
            fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
                write!(f, "{}(…)", $name)
            }
        }
    };
}

#[derive(Debug, ProvidesStaticType, NoSerialize, StarlarkPagablePanic, Allocative)]
pub struct StarTime(#[allocative(skip)] pub TimeData);
starlark_simple_value!(StarTime);
simple_display!(StarTime, "Time");

#[starlark_value(type = "Time")]
impl<'v> StarlarkValue<'v> for StarTime {
    fn get_attr(&self, attribute: &str, heap: Heap<'v>) -> Option<Value<'v>> {
        let t = &self.0;
        Some(match attribute {
            "date_iso" => heap.alloc(t.date_iso.as_str()),
            "hour_of_day" => heap.alloc(t.hour_of_day),
            "day_of_week" => heap.alloc(t.day_of_week),
            "unix_time_in_ms" => heap.alloc(t.unix_time_in_ms),
            _ => return None,
        })
    }
    fn dir_attr(&self) -> Vec<String> {
        ["date_iso", "hour_of_day", "day_of_week", "unix_time_in_ms"]
            .map(String::from)
            .to_vec()
    }
}

#[derive(Debug, ProvidesStaticType, NoSerialize, StarlarkPagablePanic, Allocative)]
pub struct StarPrevious(#[allocative(skip)] pub PreviousData);
starlark_simple_value!(StarPrevious);
simple_display!(StarPrevious, "PreviousReading");

#[starlark_value(type = "PreviousReading")]
impl<'v> StarlarkValue<'v> for StarPrevious {
    fn get_attr(&self, attribute: &str, heap: Heap<'v>) -> Option<Value<'v>> {
        let p = &self.0;
        Some(match attribute {
            "verdict_kind" => heap.alloc(StarVerdict::kind_value(p.verdict_kind)),
            "read_at" => heap.alloc(StarTime(p.read_at.clone())),
            "last_passed_at" => match &p.last_passed_at {
                Some(t) => heap.alloc(StarTime(t.clone())),
                None => Value::new_none(),
            },
            _ => return None,
        })
    }
    fn dir_attr(&self) -> Vec<String> {
        ["verdict_kind", "read_at", "last_passed_at"]
            .map(String::from)
            .to_vec()
    }
}

#[derive(Debug, ProvidesStaticType, NoSerialize, StarlarkPagablePanic, Allocative)]
pub struct StarOutput(#[allocative(skip)] pub CommandOutput);
starlark_simple_value!(StarOutput);
simple_display!(StarOutput, "CommandOutput");

#[starlark_value(type = "CommandOutput")]
impl<'v> StarlarkValue<'v> for StarOutput {
    fn get_attr(&self, attribute: &str, heap: Heap<'v>) -> Option<Value<'v>> {
        let o = &self.0;
        Some(match attribute {
            "exit_code" => heap.alloc(o.exit_code),
            "standard_output" => heap.alloc(o.standard_output.as_str()),
            "standard_error" => heap.alloc(o.standard_error.as_str()),
            _ => return None,
        })
    }
    fn dir_attr(&self) -> Vec<String> {
        ["exit_code", "standard_output", "standard_error"]
            .map(String::from)
            .to_vec()
    }
}

#[derive(Debug, ProvidesStaticType, NoSerialize, StarlarkPagablePanic, Allocative)]
pub struct StarCmdError(#[allocative(skip)] pub CommandError);
starlark_simple_value!(StarCmdError);
simple_display!(StarCmdError, "CommandError");

#[starlark_value(type = "CommandError")]
impl<'v> StarlarkValue<'v> for StarCmdError {
    fn get_attr(&self, attribute: &str, heap: Heap<'v>) -> Option<Value<'v>> {
        Some(match attribute {
            "kind" => heap.alloc(self.0.kind.name()),
            "message" => heap.alloc(self.0.message.as_str()),
            _ => return None,
        })
    }
    fn dir_attr(&self) -> Vec<String> {
        ["kind", "message"].map(String::from).to_vec()
    }
}

#[derive(Debug, ProvidesStaticType, NoSerialize, StarlarkPagablePanic, Allocative)]
pub struct StarFixtureError(#[allocative(skip)] pub crate::rig::fixture::SharedFixtureError);
starlark_simple_value!(StarFixtureError);
simple_display!(StarFixtureError, "SharedFixtureError");

#[starlark_value(type = "SharedFixtureError")]
impl<'v> StarlarkValue<'v> for StarFixtureError {
    fn get_attr(&self, attribute: &str, heap: Heap<'v>) -> Option<Value<'v>> {
        Some(match attribute {
            "kind" => heap.alloc(self.0.kind.name()),
            "message" => heap.alloc(self.0.message.as_str()),
            _ => return None,
        })
    }
    fn dir_attr(&self) -> Vec<String> {
        ["kind", "message"].map(String::from).to_vec()
    }
}

#[derive(Debug, Clone)]
pub enum ResultValue {
    Output(CommandOutput),
    Text(String),
    /// What `list_files` gives.
    Paths(Vec<String>),
    /// A shared fixture's value, on a frozen heap the evaluation that asked for it keeps alive.
    Json(FrozenValue),
}

#[derive(Debug, Clone)]
pub enum ResultError {
    Command(CommandError),
    SharedFixture(crate::rig::fixture::SharedFixtureError),
}

#[derive(Debug, ProvidesStaticType, NoSerialize, StarlarkPagablePanic, Allocative)]
pub struct StarResult(#[allocative(skip)] pub Result<ResultValue, ResultError>);
starlark_simple_value!(StarResult);

impl fmt::Display for StarResult {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match &self.0 {
            Ok(_) => f.write_str("Ok(…)"),
            Err(ResultError::Command(e)) => write!(f, "Err({}: {})", e.kind.name(), e.message),
            Err(ResultError::SharedFixture(e)) => {
                write!(f, "Err({}: {})", e.kind.name(), e.message)
            }
        }
    }
}

#[starlark_value(type = "Result")]
impl<'v> StarlarkValue<'v> for StarResult {
    fn get_attr(&self, attribute: &str, heap: Heap<'v>) -> Option<Value<'v>> {
        match attribute {
            "is_ok" => Some(Value::new_bool(self.0.is_ok())),
            "value" => match &self.0 {
                Ok(ResultValue::Output(o)) => Some(heap.alloc(StarOutput(o.clone()))),
                Ok(ResultValue::Text(t)) => Some(heap.alloc(t.as_str())),
                Ok(ResultValue::Paths(p)) => Some(heap.alloc(starlark::values::list::AllocList(
                    p.iter().map(String::as_str),
                ))),
                Ok(ResultValue::Json(v)) => Some(v.to_value()),
                Err(_) => None,
            },
            "error" => match &self.0 {
                Err(ResultError::Command(e)) => Some(heap.alloc(StarCmdError(e.clone()))),
                Err(ResultError::SharedFixture(e)) => Some(heap.alloc(StarFixtureError(e.clone()))),
                Ok(_) => None,
            },
            _ => None,
        }
    }

    // Only the side it holds, so reading the other side's attribute never suggests that very
    // attribute.
    fn has_attr(&self, attribute: &str, _heap: Heap<'v>) -> bool {
        self.dir_attr().iter().any(|a| a == attribute)
    }

    fn dir_attr(&self) -> Vec<String> {
        let side = if self.0.is_ok() { "value" } else { "error" };
        ["is_ok", side].map(String::from).to_vec()
    }
}

#[cfg(all(test, rigs))]
#[path = "../../.oughta/rigs/hash_files_fingerprints_contents/unit.rs"]
mod hash_files_fingerprints_contents;
