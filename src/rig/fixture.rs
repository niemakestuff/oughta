//! Shared fixtures: `SharedFixture(create_value, timeout_in_ms)`, declared in `.oughta/shared/`,
//! and `ctx.use_shared_fixture(fixture)`, which gives every probe of a run the same value,
//! created once, when a probe first asks.
//!
//! A fixture holds no state: its file and the name it's bound to identify it. Each run keeps the
//! values in `SharedFixtures`. The first probe that asks starts the creation on a thread of its
//! own, which loads the fixture's file anew and calls its function with a
//! `SharedFixtureContext` under the fixture's own time limit; every probe that asks, the first
//! included, waits for it within its own time limit. So the value is the same whichever probe asks
//! first (G3), and the run waits for every creation to end before it hashes the boundary again
//! (G5).

use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Condvar, LazyLock, Mutex};
use std::time::{Duration, Instant};

use allocative::Allocative;
use starlark::coerce::Coerce;
use starlark::eval::{Arguments, Evaluator};
use starlark::typing::{ParamIsRequired, ParamSpec, Ty};
use starlark::values::{
    Freeze, FrozenHeap, Heap, NoSerialize, OwnedFrozenValue, ProvidesStaticType,
    StarlarkPagablePanic, StarlarkValue, Trace, Value, ValueLifetimeless, ValueLike,
    starlark_value,
};
use starlark::{starlark_complex_value, starlark_simple_value};

use crate::drift::Workspace;
use crate::rig::builder::{TIMEOUT_RULE, timeout_in_ms};
use crate::rig::context::{
    ContextRole, CtxInner, ReadingEnv, ResultError, ResultValue, context_type,
};
use crate::rig::types::{callable_user_type, function};
use crate::rig::{INTERRUPTED, rig_error};

/// The parameters of `SharedFixture`.
pub const PARAMETERS: [&str; 2] = ["create_value", "timeout_in_ms"];

/// Where fixtures are declared, relative to the project root.
const SHARED: &str = ".oughta/shared/";

/// How a fixture's value couldn't be created.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SharedFixtureErrorKind {
    Failed,
    TimedOut,
}

impl SharedFixtureErrorKind {
    pub fn name(self) -> &'static str {
        match self {
            SharedFixtureErrorKind::Failed => "Failed",
            SharedFixtureErrorKind::TimedOut => "TimedOut",
        }
    }
}

/// `SharedFixtureError`: why there's no value, the same for every probe of the run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SharedFixtureError {
    pub kind: SharedFixtureErrorKind,
    pub message: String,
}

// ---- `SharedFixture(create_value, timeout_in_ms)` ----

#[derive(
    Clone,
    Debug,
    Coerce,
    Trace,
    Freeze,
    NoSerialize,
    ProvidesStaticType,
    Allocative,
    StarlarkPagablePanic,
)]
#[repr(C)]
pub struct SharedFixtureValueGen<V: ValueLifetimeless> {
    pub create_value: V,
    #[freeze(identity)]
    #[trace(static)]
    pub timeout_in_ms: u64,
    /// The file it's declared in, relative to the project root.
    #[freeze(identity)]
    #[trace(static)]
    pub file: String,
}

starlark_complex_value!(pub SharedFixtureValue);

impl<V: ValueLifetimeless> fmt::Display for SharedFixtureValueGen<V> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("SharedFixture(…)")
    }
}

#[starlark_value(type = "SharedFixture")]
impl<'v, V: ValueLike<'v>> StarlarkValue<'v> for SharedFixtureValueGen<V> where
    Self: ProvidesStaticType<'v>
{
}

/// `SharedFixture`, the type.
pub static TY_SHARED_FIXTURE: LazyLock<Ty> =
    LazyLock::new(Ty::starlark_value::<SharedFixtureValue<'static>>);

/// The global `SharedFixture`, as the typechecker sees it: called with the creating function by
/// position and `timeout_in_ms` by name, both required.
static TY_DECLARE: LazyLock<Ty> = LazyLock::new(|| {
    let create = function(
        vec![context_type(ContextRole::SharedFixture, None)],
        vec![],
        Ty::any(),
    );
    let params = ParamSpec::new_parts(
        [(ParamIsRequired::Yes, create)],
        [],
        None,
        [(PARAMETERS[1].into(), ParamIsRequired::Yes, Ty::int())],
        None,
    )
    .expect("valid params");
    callable_user_type::<SharedFixtureNamespace>(
        "type[SharedFixture]",
        &[],
        vec![],
        Some(Ty::function(params, TY_SHARED_FIXTURE.clone())),
    )
});

/// The global `SharedFixture`: declares a fixture, and is its type in annotations.
#[derive(Debug, ProvidesStaticType, NoSerialize, StarlarkPagablePanic, Allocative)]
pub struct SharedFixtureNamespace;
starlark_simple_value!(SharedFixtureNamespace);

impl fmt::Display for SharedFixtureNamespace {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("SharedFixture")
    }
}

/// The file whose top level is being evaluated: where the outermost call with a location is.
fn evaluated_file(eval: &Evaluator) -> Option<String> {
    (0..eval.call_stack_count())
        .rev()
        .find_map(|n| eval.call_stack_nth_location(n))
        .map(|l| l.filename().to_string())
}

#[starlark_value(type = "type[SharedFixture]")]
impl<'v> StarlarkValue<'v> for SharedFixtureNamespace {
    fn eval_type(&self) -> Option<Ty> {
        Some(TY_SHARED_FIXTURE.clone())
    }

    fn typechecker_ty(&self) -> Option<Ty> {
        Some(TY_DECLARE.clone())
    }

    fn invoke(
        &self,
        _me: Value<'v>,
        args: &Arguments<'v, '_>,
        eval: &mut Evaluator<'v, '_, '_>,
    ) -> starlark::Result<Value<'v>> {
        const SHAPE: &str = "SharedFixture(create_value, timeout_in_ms = 60000)";
        let file = evaluated_file(eval).unwrap_or_default();
        if !file.starts_with(SHARED) {
            return Err(rig_error(&format!(
                "SharedFixture is declared only in {SHARED}, not in {file}: move `NAME = {SHAPE}` into a file there, and load it with load(\"shared:FILE.star\", \"NAME\")"
            )));
        }
        let heap = eval.heap();
        let positional: Vec<Value<'v>> = args.positions(heap)?.collect();
        let mut timeout = None;
        for (name, value) in args.names_map()? {
            if name.as_str() != PARAMETERS[1] {
                return Err(rig_error(&format!(
                    "SharedFixture has no parameter `{}`: {SHAPE}",
                    name.as_str()
                )));
            }
            timeout = Some(value);
        }
        let [create_value] = positional[..] else {
            return Err(rig_error(&format!(
                "SharedFixture takes the function that creates the value by position: {SHAPE}"
            )));
        };
        let Some(timeout) = timeout else {
            return Err(rig_error(&format!(
                "SharedFixture needs timeout_in_ms: {SHAPE}"
            )));
        };
        let ms = (timeout.get_type() == "int")
            .then(|| timeout_in_ms(timeout.unpack_i32()))
            .flatten()
            .ok_or_else(|| rig_error(&format!("SharedFixture: {TIMEOUT_RULE}")))?;
        crate::rig::check_creating_function(create_value).map_err(|e| rig_error(&e))?;
        Ok(heap.alloc(SharedFixtureValue {
            create_value,
            timeout_in_ms: ms,
            file,
        }))
    }
}

// ---- `ctx.use_shared_fixture(fixture)` ----

/// The name `fixture`, declared in `file`, is bound to at its top level: the first in order when
/// several are.
fn bound_name<'v>(
    i: &CtxInner,
    file: &str,
    fixture: Value<'v>,
    eval: &mut Evaluator<'v, '_, '_>,
) -> Option<String> {
    let (_, module) = i.loaded.shared.iter().find(|(f, _)| f == file)?;
    let mut names: Vec<String> = module
        .names()
        .map(|n| n.as_str().to_string())
        .filter(|n| {
            module
                .get(n)
                .is_ok_and(|v| crate::rig::context::frozen_in(&v, eval).ptr_eq(fixture))
        })
        .collect();
    names.sort();
    names.into_iter().next()
}

/// `ctx.use_shared_fixture(fixture)`: its value, created by this run's first probe that asked,
/// once this probe's time limit allows waiting for it.
pub fn use_shared_fixture<'v>(
    i: &CtxInner,
    fixture: Value<'v>,
    eval: &mut Evaluator<'v, '_, '_>,
) -> starlark::Result<Result<ResultValue, ResultError>> {
    let Some(declared) = SharedFixtureValue::from_value(fixture) else {
        return Err(rig_error(&format!(
            "ctx.use_shared_fixture takes a SharedFixture declared in {SHARED}, not `{fixture}`"
        )));
    };
    let Some(fixtures) = &i.env.fixtures else {
        return Err(rig_error(
            "ctx.use_shared_fixture: oughta drill and the drill gate of oughta lock run no shared fixture; a drill probe gets its input only through `param`",
        ));
    };
    let file = declared.file.clone();
    let Some(name) = bound_name(i, &file, fixture, eval) else {
        return Err(rig_error(&format!(
            "ctx.use_shared_fixture: the fixture isn't bound to a name at the top level of {file}; declare it there as `NAME = SharedFixture(...)`"
        )));
    };
    let timeout = Duration::from_millis(declared.timeout_in_ms);
    let (created, outside_tests) = fixtures.wait_for(&file, &name, timeout, &i.deadline)?;
    crate::rig::context::attribute_outside_tests(i, &outside_tests);
    Ok(match created {
        // SAFETY: as in `frozen_in`: the evaluator's frozen heap keeps the value's heap alive for
        // the rest of the evaluation, which outlives the result.
        Ok(owned) => Ok(ResultValue::Json(unsafe {
            owned.owned_frozen_value(eval.frozen_heap())
        })),
        Err(e) => Err(ResultError::SharedFixture(e)),
    })
}

// ---- a run's fixtures ----

type Created = Result<OwnedFrozenValue, SharedFixtureError>;

#[derive(Default)]
struct Entry {
    created: Mutex<Option<Created>>,
    /// The test files outside `.oughta/shared/` its creating function ran
    /// (`rig::outside_tests`), set before `created`.
    outside_tests: Mutex<Vec<String>>,
    ready: Condvar,
}

/// The shared fixtures of one run, by file and name, each created at most once.
pub struct SharedFixtures {
    ws: Arc<Workspace>,
    /// What creating functions get: the run's time, tracker and minimal environment, no other
    /// rigs and no fixtures.
    env: Arc<ReadingEnv>,
    entries: Mutex<HashMap<(String, String), Arc<Entry>>>,
    creating: Mutex<Vec<std::thread::JoinHandle<()>>>,
}

impl SharedFixtures {
    pub fn new(ws: Arc<Workspace>, env: Arc<ReadingEnv>) -> Arc<SharedFixtures> {
        Arc::new(SharedFixtures {
            ws,
            env,
            entries: Mutex::new(HashMap::new()),
            creating: Mutex::new(Vec::new()),
        })
    }

    /// The value of the fixture `name` in `file`, starting its creation if no probe asked yet,
    /// with the test files it ran (`Entry::outside_tests`), once it's created or failed; an
    /// error when `deadline` passes or on Ctrl-C first.
    fn wait_for(
        self: &Arc<Self>,
        file: &str,
        name: &str,
        timeout: Duration,
        deadline: &Mutex<Instant>,
    ) -> starlark::Result<(Created, Vec<String>)> {
        let (entry, new) = {
            let mut entries = self.entries.lock().unwrap();
            let key = (file.to_string(), name.to_string());
            match entries.get(&key) {
                Some(entry) => (entry.clone(), false),
                None => {
                    let entry = Arc::new(Entry::default());
                    entries.insert(key, entry.clone());
                    (entry, true)
                }
            }
        };
        if new {
            let (all, made) = (self.clone(), entry.clone());
            let (file, name) = (file.to_string(), name.to_string());
            // Refused a thread, the probe that asked creates it.
            let thread = crate::drift::start_or_run_here(crate::STACK_SIZE, move || {
                let deadline = Instant::now() + timeout;
                // Its own environment, to tell the tests it runs from other fixtures'.
                let env = Arc::new(ReadingEnv {
                    project_root: all.env.project_root.clone(),
                    now: all.env.now.clone(),
                    tracker: all.env.tracker.clone(),
                    minimal_env: all.env.minimal_env.clone(),
                    other_rigs: all.env.other_rigs.clone(),
                    in_drill: all.env.in_drill,
                    fixtures: all.env.fixtures.clone(),
                    outside_tests: Mutex::default(),
                });
                let created =
                    crate::rig::create_shared_fixture(&all.ws, &env, &file, &name, deadline);
                *made.outside_tests.lock().unwrap() =
                    std::mem::take(&mut *env.outside_tests.lock().unwrap());
                *made.created.lock().unwrap() = Some(created);
                made.ready.notify_all();
            });
            if let Some(thread) = thread {
                self.creating.lock().unwrap().push(thread);
            }
        }
        let mut created = entry.created.lock().unwrap();
        loop {
            if let Some(c) = &*created {
                return Ok((c.clone(), entry.outside_tests.lock().unwrap().clone()));
            }
            if INTERRUPTED.load(std::sync::atomic::Ordering::Relaxed) {
                return Err(rig_error("interrupted"));
            }
            let left = deadline
                .lock()
                .unwrap()
                .saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(rig_error("timeout"));
            }
            created = entry
                .ready
                .wait_timeout(created, left.min(Duration::from_millis(100)))
                .unwrap()
                .0;
        }
    }

    /// Waits for every creation started so far to end: their own time limits bound it.
    pub fn finish(&self) {
        let creating = std::mem::take(&mut *self.creating.lock().unwrap());
        for thread in creating {
            let _ = thread.join();
        }
    }
}

/// `value` as a frozen JSON value, or why it isn't JSON.
pub fn frozen_json<'v>(
    value: Value<'v>,
    eval: &mut Evaluator<'v, '_, '_>,
) -> Result<OwnedFrozenValue, String> {
    let heap: Heap<'v> = eval.heap();
    let limit = crate::rig::context::MAX_STORE_NESTING;
    if crate::rig::context::nests_deeper(value, limit, heap) {
        return Err(format!(
            "the value nests more than {limit} levels deep (lists, tuples, dicts and records); a shared fixture's value nests at most {limit}"
        ));
    }
    const JSON: &str = "a shared fixture's value must be JSON: str, int, float, bool, None, lists and dicts with str keys";
    let text = value.to_json().map_err(|e| format!("{JSON}: {e}"))?;
    let json: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let back = heap.alloc(json.clone());
    if !value.equals(back).map_err(|e| e.to_string())? {
        return Err(format!(
            "{JSON}; {}",
            crate::rig::context::read_back_difference(value, back, heap)
        ));
    }
    let frozen = FrozenHeap::new();
    let v = frozen.alloc(json);
    // SAFETY: `v` lives on `frozen`, which the value owns from here on.
    Ok(unsafe { OwnedFrozenValue::new(frozen.into_ref(), v) })
}
