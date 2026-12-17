//! Rigs: `rig.star` loaded and checked in the embedded Starlark interpreter (section 4.2).

use std::collections::BTreeSet;

use crate::drift::Workspace;

/// Checks the rig of concrete ought `i`; returns the names of the rigs it loads.
/// `Err` is why the ought is BROKEN.
pub fn check(ws: &Workspace, i: usize) -> Result<BTreeSet<String>, String> {
    let name = &ws.spec.oughts[i].name;
    let rig_star = ws.project.rig_dir(name).join("rig.star");
    if !rig_star.is_file() {
        return Err(format!(".oughta/rigs/{name}/rig.star is missing"));
    }
    if ws.ignores.is_ignored(&rig_star, false) {
        return Err(format!(
            ".oughta/rigs/{name}/rig.star is matched by a .gitignore, so it can't be hashed"
        ));
    }
    Ok(BTreeSet::new())
}

pub mod verdict;

/// An error raised inside Starlark by oughta's own types.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct RigError(pub String);

pub fn rig_error(message: &str) -> starlark::Error {
    starlark::Error::new_other(RigError(message.to_string()))
}

#[cfg(test)]
mod proto_tests {
    use starlark::environment::{GlobalsBuilder, Module};
    use starlark::eval::Evaluator;
    use starlark::syntax::{AstModule, Dialect, DialectTypes};

    fn run(src: &str) -> Result<String, String> {
        let mut gb = GlobalsBuilder::standard();
        gb.set("Verdict", super::verdict::VerdictNamespace);
        let globals = gb.build();
        let dialect = Dialect {
            enable_types: DialectTypes::Enable,
            ..Dialect::Standard
        };
        let ast =
            AstModule::parse("rig.star", src.to_string(), &dialect).map_err(|e| e.to_string())?;
        Module::with_temp_heap(|module| {
            let mut eval = Evaluator::new(&module);
            eval.enable_static_typechecking(true);
            eval.eval_module(ast, &globals)
                .map_err(|e| format!("{e:#}"))?;
            let f = module.get("probe").unwrap();
            let r = eval
                .eval_function(f, &[], &[])
                .map_err(|e| format!("{e:#}"))?;
            Ok(r.to_string())
        })
    }

    #[test]
    fn verdict_static_types() {
        assert_eq!(
            run("def probe() -> Verdict:\n    return Verdict.Pass\n").unwrap(),
            "Verdict.Pass"
        );
        assert_eq!(
            run("def probe() -> Verdict:\n    return Verdict.Fail(\"x\")\n").unwrap(),
            "Verdict.Fail(\"x\")"
        );
        let e = run("def probe() -> Verdict:\n    return Verdict.Fail\n").unwrap_err();
        assert!(e.contains("Expected type"), "{e}");
        let e = run("def probe() -> Verdict:\n    return Verdict.Pass(\"x\")\n").unwrap_err();
        assert!(e.contains("call") || e.contains("Call"), "{e}");
        let e = run("def probe() -> Verdict:\n    return Verdict.Fail(3)\n").unwrap_err();
        assert!(e.contains("Expected type"), "{e}");
        assert_eq!(run("def probe() -> bool:\n    v = Verdict.Fail(\"x\")\n    return v.kind == Verdict.Fail\n").unwrap(), "True");
        let e = run("def probe() -> bool:\n    v = Verdict.Fail(\"x\")\n    return v.kinda == Verdict.Fail\n").unwrap_err();
        assert!(e.contains("kinda"), "{e}");
        let e = run("def probe() -> str:\n    return Verdict.Fail.reason\n").unwrap_err();
        assert!(e.contains("reason"), "{e}");
    }
}
