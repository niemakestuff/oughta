//! `Rig`: what a rig's `main()` returns, built with `.cue`, `.probe` and `.drill_probe`.
//! Each method returns a new `Rig`.

use std::convert::Infallible;
use std::fmt;
use std::sync::LazyLock;

use allocative::Allocative;
use starlark::coerce::Coerce;
use starlark::environment::{Methods, MethodsBuilder, MethodsStatic};
use starlark::eval::{Arguments, Evaluator};
use starlark::starlark_complex_value;
use starlark::starlark_module;
use starlark::starlark_simple_value;
use starlark::typing::Ty;
use starlark::values::none::NoneOr;
use starlark::values::type_repr::StarlarkTypeRepr;
use starlark::values::{
    Freeze, Heap, NoSerialize, ProvidesStaticType, StarlarkPagablePanic, StarlarkValue, Trace,
    UnpackValue, Value, ValueLifetimeless, ValueLike, starlark_value,
};

use crate::rig::rig_error;
use crate::rig::types::{callable_user_type, function};

pub const DEFAULT_PROBE_TIMEOUT_MS: u64 = 60_000;

/// What a `timeout_in_ms` must be, wherever it's given.
pub const TIMEOUT_RULE: &str = "timeout_in_ms must be a positive integer, at most 2147483647";

/// A `timeout_in_ms` in milliseconds, if `ms` is a valid one.
pub fn timeout_in_ms(ms: Option<i32>) -> Option<u64> {
    ms.filter(|&ms| ms > 0).map(|ms| ms as u64)
}

/// Any int, typed `int`: one beyond 32 bits unpacks as `None`, so the error is oughta's own.
pub struct AnyInt(Option<i32>);

impl StarlarkTypeRepr for AnyInt {
    type Canonical = <i32 as StarlarkTypeRepr>::Canonical;

    fn starlark_type_repr() -> Ty {
        i32::starlark_type_repr()
    }
}

impl<'v> UnpackValue<'v> for AnyInt {
    type Error = Infallible;

    fn unpack_value_impl(value: Value<'v>) -> Result<Option<AnyInt>, Infallible> {
        Ok((value.get_type() == "int").then(|| AnyInt(value.unpack_i32())))
    }
}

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
        #[starlark(require = named, default = NoneOr::None)] timeout_in_ms: NoneOr<AnyInt>,
        heap: Heap<'v>,
    ) -> starlark::Result<Value<'v>> {
        let mut rig = self::this(this)?;
        once(!rig.probe.is_none(), "probe")?;
        rig.probe = function;
        if let NoneOr::Other(AnyInt(ms)) = timeout_in_ms {
            rig.probe_timeout_in_ms =
                self::timeout_in_ms(ms).ok_or_else(|| rig_error(TIMEOUT_RULE))?;
        }
        Ok(heap.alloc(rig))
    }

    /// Declares the drill probe and its cases: `(input, expected)` pairs, where expected is a kind,
    /// or `Verdict.Fail` or `Verdict.Unknown` called with a text the reason must contain.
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

    /// `Rig()` takes nothing and gives a `Rig`, so the typechecker checks what's done with it.
    fn typechecker_ty(&self) -> Option<Ty> {
        static TY: LazyLock<Ty> = LazyLock::new(|| {
            let call = function(vec![], vec![], Ty::starlark_value::<RigValue<'static>>());
            callable_user_type::<RigNamespace>("type[Rig]", &[], vec![], Some(call))
        });
        Some(TY.clone())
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
