//! Small helpers for oughta's Starlark types: user types with typed fields, and type values
//! usable in annotations.

use std::fmt;
use std::sync::Mutex;

use allocative::Allocative;
use starlark::starlark_simple_value;
use starlark::typing::{
    ParamIsRequired, ParamSpec, Ty, TyStarlarkValue, TyUser, TyUserFields, TyUserParams,
};
use starlark::values::typing::{TypeCompiled, TypeInstanceId};
use starlark::values::{
    Heap, NoSerialize, ProvidesStaticType, StarlarkPagablePanic, StarlarkValue, Value,
    starlark_value,
};
use starlark_map::sorted_map::SortedMap;

/// A user type over the Rust type `T`, with typed fields and supertypes.
pub fn user_type<'v, T: StarlarkValue<'v>>(
    name: &str,
    supertypes: &[&Ty],
    fields: Vec<(&str, Ty)>,
) -> Ty {
    callable_user_type::<T>(name, supertypes, fields, None)
}

/// A user type's name and fields.
type Made = (String, Vec<(String, Ty)>);

/// Every user type made so far: the rig API as the typechecker sees it.
static MADE: Mutex<Vec<Made>> = Mutex::new(Vec::new());

/// The user types made so far, by name, with their fields.
#[cfg(all(test, rigs))]
pub fn made_types() -> Vec<Made> {
    MADE.lock().unwrap().clone()
}

/// A user type as above whose values, when `call` is a function type, can be called as one.
pub fn callable_user_type<'v, T: StarlarkValue<'v>>(
    name: &str,
    supertypes: &[&Ty],
    fields: Vec<(&str, Ty)>,
    call: Option<Ty>,
) -> Ty {
    MADE.lock().unwrap().push((
        name.to_string(),
        fields
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect(),
    ));
    let known: SortedMap<String, Ty> = fields
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect();
    Ty::custom(
        TyUser::new(
            name.to_string(),
            TyStarlarkValue::new::<T>(),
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
                callable: call.and_then(|c| c.as_function().map(|f| f.callable().clone())),
                ..TyUserParams::default()
            },
        )
        .expect("valid TyUser"),
    )
}

/// A function type: required positional parameters, then optional named ones.
pub fn function(required: Vec<Ty>, optional: Vec<(&str, Ty)>, result: Ty) -> Ty {
    let params = ParamSpec::new_parts(
        required.into_iter().map(|t| (ParamIsRequired::Yes, t)),
        optional
            .into_iter()
            .map(|(n, t)| (n.into(), ParamIsRequired::No, t)),
        None,
        [],
        None,
    )
    .expect("valid params");
    Ty::function(params, result)
}

/// A global name usable only as a type in annotations (`Time`, `CommandOutput`, …).
#[derive(Debug, ProvidesStaticType, NoSerialize, StarlarkPagablePanic, Allocative)]
pub struct TypeName {
    pub name: &'static str,
    #[allocative(skip)]
    pub ty: fn() -> Ty,
}

starlark_simple_value!(TypeName);

impl fmt::Display for TypeName {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self.name)
    }
}

#[starlark_value(type = "type")]
impl<'v> StarlarkValue<'v> for TypeName {
    fn eval_type(&self) -> Option<Ty> {
        Some((self.ty)())
    }
}

/// A value whose type is `ty`: turns any `Ty` into a runtime matcher.
#[derive(Debug, ProvidesStaticType, NoSerialize, StarlarkPagablePanic, Allocative)]
struct TyHolder(#[allocative(skip)] Ty);

starlark_simple_value!(TyHolder);

impl fmt::Display for TyHolder {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[starlark_value(type = "type")]
impl<'v> StarlarkValue<'v> for TyHolder {
    fn eval_type(&self) -> Option<Ty> {
        Some(self.0.clone())
    }
}

/// Whether `value` matches the type `ty` at runtime.
pub fn matches<'v>(ty: &Ty, value: Value<'v>, heap: Heap<'v>) -> bool {
    let holder = heap.alloc(TyHolder(ty.clone()));
    match TypeCompiled::new(holder, heap) {
        Ok(t) => t.matches(value),
        Err(_) => false,
    }
}

/// The `Ty` a type value stands for (`Store`, `list[str]`), if it is one.
pub fn ty_of_type_value<'v>(value: Value<'v>, heap: Heap<'v>) -> Option<Ty> {
    TypeCompiled::new(value, heap)
        .ok()
        .map(|t| t.as_ty().clone())
}
