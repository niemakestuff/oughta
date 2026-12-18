//! `Rig`: what a rig's `main()` returns, built with `.cue`, `.probe` and `.drill_probe`.
//! Each method returns a new `Rig`.

use std::fmt;

use allocative::Allocative;
use starlark::coerce::Coerce;
use starlark::environment::{Methods, MethodsBuilder, MethodsStatic};
use starlark::eval::{Arguments, Evaluator};
use starlark::starlark_complex_value;
use starlark::starlark_module;
use starlark::starlark_simple_value;
use starlark::typing::Ty;
use starlark::values::none::NoneOr;
use starlark::values::{
    Freeze, Heap, NoSerialize, ProvidesStaticType, StarlarkPagablePanic, StarlarkValue, Trace,
    Value, ValueLifetimeless, ValueLike, starlark_value,
};

use crate::rig::rig_error;

pub const DEFAULT_PROBE_TIMEOUT_MS: u64 = 60_000;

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
pub struct RigValueGen<V: ValueLifetimeless> {
    /// `None` when unset, like the other functions.
    pub cue: V,
    pub probe: V,
    #[freeze(identity)]
    #[trace(static)]
    pub probe_timeout_in_ms: u64,
    pub drill_probe: V,
    pub drill_cases: V,
}

starlark_complex_value!(pub RigValue);

impl<V: ValueLifetimeless> fmt::Display for RigValueGen<V> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("Rig(…)")
    }
}

#[starlark_value(type = "Rig")]
impl<'v, V: ValueLike<'v>> StarlarkValue<'v> for RigValueGen<V>
where
    Self: ProvidesStaticType<'v>,
{
    fn get_methods() -> Option<&'static Methods> {
        static RES: MethodsStatic = MethodsStatic::new("Rig", rig_methods);
        Some(RES.methods())
    }
}

impl<'v> RigValue<'v> {
    fn empty() -> RigValue<'v> {
        RigValue {
            cue: Value::new_none(),
            probe: Value::new_none(),
            probe_timeout_in_ms: DEFAULT_PROBE_TIMEOUT_MS,
            drill_probe: Value::new_none(),
            drill_cases: Value::new_none(),
        }
    }
}

fn this<'v>(v: Value<'v>) -> starlark::Result<RigValue<'v>> {
    match RigValue::from_value(v) {
        Some(r) => Ok(r.clone()),
        None => Err(rig_error("not a Rig")),
    }
}

fn once(already: bool, method: &str) -> starlark::Result<()> {
    if already {
        return Err(rig_error(&format!(
            "Rig.{method} is called twice; each method at most once"
        )));
    }
    Ok(())
}

#[starlark_module]
fn rig_methods(builder: &mut MethodsBuilder) {
    /// Declares the cue: the function that decides whether to look now.
    fn cue<'v>(
        this: Value<'v>,
        #[starlark(require = pos)] function: Value<'v>,
        heap: Heap<'v>,
    ) -> starlark::Result<Value<'v>> {
        let mut rig = self::this(this)?;
        once(!rig.cue.is_none(), "cue")?;
        rig.cue = function;
        Ok(heap.alloc(rig))
    }

    /// Declares the probe and how long it may run.
    fn probe<'v>(
        this: Value<'v>,
        #[starlark(require = pos)] function: Value<'v>,
        #[starlark(require = named, default = NoneOr::None)] timeout_in_ms: NoneOr<i64>,
        heap: Heap<'v>,
    ) -> starlark::Result<Value<'v>> {
        let mut rig = self::this(this)?;
        once(!rig.probe.is_none(), "probe")?;
        rig.probe = function;
        if let NoneOr::Other(ms) = timeout_in_ms {
            if ms <= 0 || ms > i64::from(i32::MAX) {
                return Err(rig_error(
                    "timeout_in_ms must be a positive integer, at most 2147483647",
                ));
            }
            rig.probe_timeout_in_ms = ms as u64;
        }
        Ok(heap.alloc(rig))
    }

    /// Declares the drill probe and its cases: `(input, expected kind)` pairs.
    fn drill_probe<'v>(
        this: Value<'v>,
        #[starlark(require = pos)] function: Value<'v>,
        #[starlark(require = named)] cases: Value<'v>,
        heap: Heap<'v>,
    ) -> starlark::Result<Value<'v>> {
        let mut rig = self::this(this)?;
        once(!rig.drill_probe.is_none(), "drill_probe")?;
        rig.drill_probe = function;
        rig.drill_cases = cases;
        Ok(heap.alloc(rig))
    }
}

/// The global `Rig`: `Rig()` starts a builder; `Rig` is also the type in `-> Rig`.
#[derive(Debug, ProvidesStaticType, NoSerialize, StarlarkPagablePanic, Allocative)]
pub struct RigNamespace;
starlark_simple_value!(RigNamespace);

impl fmt::Display for RigNamespace {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("Rig")
    }
}

#[starlark_value(type = "type[Rig]")]
impl<'v> StarlarkValue<'v> for RigNamespace {
    fn eval_type(&self) -> Option<Ty> {
        Some(Ty::starlark_value::<RigValue<'static>>())
    }

    fn invoke(
        &self,
        _me: Value<'v>,
        args: &Arguments<'v, '_>,
        eval: &mut Evaluator<'v, '_, '_>,
    ) -> starlark::Result<Value<'v>> {
        args.no_named_args()?;
        args.no_positional_args(eval.heap())?;
        Ok(eval.heap().alloc(RigValue::empty()))
    }
}
