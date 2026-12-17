//! `Verdict` in Starlark: `Verdict.Pass`, `Verdict.Fail(reason)`,
//! `Verdict.Unknown(reason)` and the kinds used for comparisons.
//!
//! One Rust type holds both an uncalled kind (`Verdict.Fail`) and a called verdict
//! (`Verdict.Fail("why")`); the static types below tell them apart.

use std::fmt;
use std::sync::LazyLock;

use allocative::Allocative;
use starlark::eval::{Arguments, Evaluator};
use starlark::starlark_simple_value;
use starlark::typing::{
    ParamIsRequired, ParamSpec, Ty, TyStarlarkValue, TyUser, TyUserFields, TyUserParams,
};
use starlark::values::typing::TypeInstanceId;
use starlark::values::{
    Heap, NoSerialize, ProvidesStaticType, StarlarkPagablePanic, StarlarkValue, Value, ValueLike,
    starlark_value,
};
use starlark_map::sorted_map::SortedMap;

use crate::rig::rig_error;
use crate::verdict::VerdictKind;

/// A verdict kind (uncalled) or a verdict (called, with its reason).
#[derive(
    Debug, Clone, PartialEq, Eq, ProvidesStaticType, NoSerialize, StarlarkPagablePanic, Allocative,
)]
pub struct StarVerdict {
    #[allocative(skip)]
    pub kind: VerdictKind,
    /// `None` for an uncalled kind.
    pub reason: Option<String>,
}

starlark_simple_value!(StarVerdict);

impl fmt::Display for StarVerdict {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let name = kind_name(self.kind);
        match &self.reason {
            None => write!(f, "Verdict.{name}"),
            Some(r) => write!(f, "Verdict.{name}({r:?})"),
        }
    }
}

pub fn kind_name(kind: VerdictKind) -> &'static str {
    match kind {
        VerdictKind::Pass => "Pass",
        VerdictKind::Fail => "Fail",
        VerdictKind::Unknown => "Unknown",
        VerdictKind::Error => "Error",
    }
}

impl StarVerdict {
    pub fn kind_value(kind: VerdictKind) -> StarVerdict {
        StarVerdict { kind, reason: None }
    }

    /// What a probe returned, as a verdict: a called verdict, or the uncalled `Verdict.Pass`.
    pub fn as_returned(&self) -> Result<(VerdictKind, String), String> {
        match (&self.reason, self.kind) {
            (Some(r), k) => Ok((k, r.clone())),
            (None, VerdictKind::Pass) => Ok((VerdictKind::Pass, String::new())),
            (None, VerdictKind::Error) => Err(
                "returned Verdict.Error, which a rig can't return: return Verdict.Fail(\"reason\") or Verdict.Unknown(\"reason\")"
                    .into(),
            ),
            (None, k) => Err(format!(
                "returned the kind Verdict.{0} instead of a verdict: return Verdict.{0}(\"reason\")",
                kind_name(k)
            )),
        }
    }
}

fn user(name: &str, supertypes: &[&Ty], fields: Vec<(&str, Ty)>, callable: Option<Ty>) -> Ty {
    let known: SortedMap<String, Ty> = fields
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect();
    let callable = callable.and_then(|c| c.as_function().map(|f| f.callable().clone()));
    Ty::custom(
        TyUser::new(
            name.to_string(),
            TyStarlarkValue::new::<StarVerdict>(),
            TypeInstanceId::r#gen(),
            TyUserParams {
                supertypes: supertypes
                    .iter()
                    .flat_map(|t| t.iter_union().iter().cloned())
                    .collect(),
                fields: TyUserFields {
                    known,
                    unknown: false,
                },
                callable,
                ..TyUserParams::default()
            },
        )
        .expect("valid TyUser"),
    )
}

/// `VerdictKind`: what `.kind` returns.
pub static TY_KIND: LazyLock<Ty> = LazyLock::new(|| user("VerdictKind", &[], vec![], None));
/// `Verdict`: what probes return.
pub static TY_VERDICT: LazyLock<Ty> = LazyLock::new(|| {
    user(
        "Verdict",
        &[],
        vec![("kind", TY_KIND.clone()), ("reason", Ty::string())],
        None,
    )
});
/// `Verdict.Pass`: a kind, and a verdict too.
static TY_PASS: LazyLock<Ty> = LazyLock::new(|| {
    user(
        "Verdict.Pass",
        &[&TY_VERDICT, &TY_KIND],
        vec![("kind", TY_KIND.clone()), ("reason", Ty::string())],
        Some(uncallable()),
    )
});
/// The call type of `Verdict.Pass` and `Verdict.Error`: its one parameter's type is held by
/// no value, so the static typechecker rejects any call, with or without arguments.
fn uncallable() -> Ty {
    static NO_VALUE: LazyLock<Ty> =
        LazyLock::new(|| user("nothing: this kind can't be called", &[], vec![], None));
    let params = ParamSpec::new_parts(
        [(ParamIsRequired::Yes, NO_VALUE.clone())],
        [],
        None,
        [],
        None,
    )
    .expect("valid params");
    Ty::function(params, Ty::never())
}
fn with_reason(name: &str) -> Ty {
    let params = ParamSpec::new_parts([(ParamIsRequired::Yes, Ty::string())], [], None, [], None)
        .expect("valid params");
    user(
        name,
        &[&TY_KIND],
        vec![],
        Some(Ty::function(params, TY_VERDICT.clone())),
    )
}
static TY_FAIL: LazyLock<Ty> = LazyLock::new(|| with_reason("Verdict.Fail"));
static TY_UNKNOWN: LazyLock<Ty> = LazyLock::new(|| with_reason("Verdict.Unknown"));
static TY_ERROR: LazyLock<Ty> =
    LazyLock::new(|| user("Verdict.Error", &[&TY_KIND], vec![], Some(uncallable())));

pub fn ty_of(v: &StarVerdict) -> Ty {
    match (v.kind, &v.reason) {
        (_, Some(_)) => TY_VERDICT.clone(),
        (VerdictKind::Pass, None) => TY_PASS.clone(),
        (VerdictKind::Fail, None) => TY_FAIL.clone(),
        (VerdictKind::Unknown, None) => TY_UNKNOWN.clone(),
        (VerdictKind::Error, None) => TY_ERROR.clone(),
    }
}

#[starlark_value(type = "Verdict")]
impl<'v> StarlarkValue<'v> for StarVerdict {
    fn typechecker_ty(&self) -> Option<Ty> {
        Some(ty_of(self))
    }

    fn get_attr(&self, attribute: &str, heap: Heap<'v>) -> Option<Value<'v>> {
        let is_verdict = self.reason.is_some() || self.kind == VerdictKind::Pass;
        match attribute {
            "kind" if is_verdict => Some(heap.alloc(StarVerdict::kind_value(self.kind))),
            "reason" if is_verdict => Some(heap.alloc(self.reason.clone().unwrap_or_default())),
            _ => None,
        }
    }

    fn dir_attr(&self) -> Vec<String> {
        vec!["kind".into(), "reason".into()]
    }

    fn equals(&self, other: Value<'v>) -> starlark::Result<bool> {
        let Some(other) = other.downcast_ref::<StarVerdict>() else {
            return Ok(false);
        };
        match (&self.reason, &other.reason) {
            (None, None) => Ok(self.kind == other.kind),
            (Some(_), Some(_)) => Ok(self == other),
            _ => Err(rig_error(
                "can't compare a Verdict with a kind using ==: compare its kind instead, as in `v.kind == Verdict.Fail`",
            )),
        }
    }

    fn invoke(
        &self,
        _me: Value<'v>,
        args: &Arguments<'v, '_>,
        eval: &mut Evaluator<'v, '_, '_>,
    ) -> starlark::Result<Value<'v>> {
        let name = kind_name(self.kind);
        if self.reason.is_some() || matches!(self.kind, VerdictKind::Pass | VerdictKind::Error) {
            return Err(rig_error(&format!(
                "Verdict.{name} can't be called{}",
                if self.kind == VerdictKind::Pass {
                    ": return Verdict.Pass"
                } else {
                    ""
                }
            )));
        }
        args.no_named_args()?;
        let reason = args.positional1(eval.heap())?;
        let Some(reason) = reason.unpack_str() else {
            return Err(rig_error(&format!("Verdict.{name} takes a reason string")));
        };
        if reason.trim().is_empty() {
            return Err(rig_error(&format!(
                "Verdict.{name} needs a non-empty reason, so agents learn why"
            )));
        }
        Ok(eval.heap().alloc(StarVerdict {
            kind: self.kind,
            reason: Some(reason.to_string()),
        }))
    }
}

/// The global `Verdict`: holds the kinds, and is the type of verdicts in annotations.
#[derive(Debug, ProvidesStaticType, NoSerialize, StarlarkPagablePanic, Allocative)]
pub struct VerdictNamespace;

starlark_simple_value!(VerdictNamespace);

impl fmt::Display for VerdictNamespace {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("Verdict")
    }
}

static TY_NAMESPACE: LazyLock<Ty> = LazyLock::new(|| {
    let known: SortedMap<String, Ty> = [
        ("Pass", &*TY_PASS),
        ("Fail", &*TY_FAIL),
        ("Unknown", &*TY_UNKNOWN),
        ("Error", &*TY_ERROR),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v.clone()))
    .collect();
    Ty::custom(
        TyUser::new(
            "type[Verdict]".to_string(),
            TyStarlarkValue::new::<VerdictNamespace>(),
            TypeInstanceId::r#gen(),
            TyUserParams {
                fields: TyUserFields {
                    known,
                    unknown: false,
                },
                ..TyUserParams::default()
            },
        )
        .expect("valid TyUser"),
    )
});

#[starlark_value(type = "type[Verdict]")]
impl<'v> StarlarkValue<'v> for VerdictNamespace {
    fn eval_type(&self) -> Option<Ty> {
        Some(TY_VERDICT.clone())
    }

    fn typechecker_ty(&self) -> Option<Ty> {
        Some(TY_NAMESPACE.clone())
    }

    fn get_attr(&self, attribute: &str, heap: Heap<'v>) -> Option<Value<'v>> {
        let kind = match attribute {
            "Pass" => VerdictKind::Pass,
            "Fail" => VerdictKind::Fail,
            "Unknown" => VerdictKind::Unknown,
            "Error" => VerdictKind::Error,
            _ => return None,
        };
        Some(heap.alloc(StarVerdict::kind_value(kind)))
    }

    fn dir_attr(&self) -> Vec<String> {
        ["Pass", "Fail", "Unknown", "Error"]
            .map(String::from)
            .to_vec()
    }
}
