use super::*;
use starlark::syntax::ast::{AssignTarget, AssignTargetP, AstExpr, ExprP};

/// Methods that change the list or dict they're called on.
const MUTATING: &[&str] = &[
    "append",
    "clear",
    "extend",
    "insert",
    "pop",
    "popitem",
    "remove",
    "setdefault",
    "update",
];

fn upper_case(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_uppercase())
        && name
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

/// The UPPER_CASE names a target binds, and whether it changes a part of one (`NAME[k] = v`).
fn bound(target: &AssignTarget, out: &mut Vec<(String, bool)>) {
    match target {
        AssignTargetP::Identifier(i) if upper_case(&i.node.ident) => {
            out.push((i.node.ident.clone(), false));
        }
        AssignTargetP::Identifier(_) => {}
        AssignTargetP::Tuple(parts) => parts.iter().for_each(|p| bound(&p.node, out)),
        AssignTargetP::Index(pair) => {
            if let ExprP::Identifier(i) = &pair.0.node
                && upper_case(&i.node.ident)
            {
                out.push((i.node.ident.clone(), true));
            }
        }
        AssignTargetP::Dot(base, _) => {
            if let ExprP::Identifier(i) = &base.node
                && upper_case(&i.node.ident)
            {
                out.push((i.node.ident.clone(), true));
            }
        }
    }
}

/// Mutating method calls on UPPER_CASE names in `expr` and everything in it.
fn mutated(expr: &AstExpr, out: &mut Vec<String>) {
    if let ExprP::Call(f, _) = &expr.node
        && let ExprP::Dot(base, method) = &f.node
        && let ExprP::Identifier(i) = &base.node
        && upper_case(&i.node.ident)
        && MUTATING.contains(&method.node.as_str())
    {
        out.push(format!("{}.{}", i.node.ident, method.node));
    }
    expr.visit_expr(|e| mutated(e, out));
}

/// Why each UPPER_CASE name in `code` may not hold a value that never changes: bound more than
/// once, bound inside a function or loop, modified in place, or a part of it changed.
fn problems(code: &str) -> Result<Vec<String>, String> {
    let ast = AstModule::parse("x.star", code.to_string(), &DIALECT).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    let mut top_level = BTreeSet::new();
    let root = ast.statement();
    let top: Vec<&AstStmt> = match &root.node {
        StmtP::Statements(s) => s.iter().collect(),
        _ => vec![root],
    };
    let mut checked = Vec::new();
    for stmt in top {
        if let StmtP::Assign(a) = &stmt.node {
            let mut names = Vec::new();
            bound(&a.lhs.node, &mut names);
            for (name, part) in names {
                if part {
                    out.push(format!("a part of {name} is changed"));
                } else if !top_level.insert(name.clone()) {
                    out.push(format!("{name} is bound twice"));
                }
            }
            checked.push(stmt);
        }
    }
    // Inside functions, loops and conditions, and everywhere an expression can change one: every
    // statement but the top-level assignments checked above.
    let mut inner = Vec::new();
    walk_defs(root, &mut |stmt| {
        let names = match &stmt.node {
            StmtP::Assign(a) if !checked.iter().any(|s| std::ptr::eq(*s, stmt)) => {
                let mut n = Vec::new();
                bound(&a.lhs.node, &mut n);
                n
            }
            StmtP::AssignModify(lhs, _, _) => {
                let mut n = Vec::new();
                bound(&lhs.node, &mut n);
                n.into_iter().map(|(name, _)| (name, true)).collect()
            }
            StmtP::For(f) => {
                let mut n = Vec::new();
                bound(&f.var.node, &mut n);
                n
            }
            _ => Vec::new(),
        };
        for (name, part) in names {
            inner.push(if part {
                format!("{name} is changed in place")
            } else {
                format!("{name} is bound inside a function, loop or condition")
            });
        }
        stmt.visit_expr(|e| {
            let mut calls = Vec::new();
            mutated(e, &mut calls);
            inner.extend(calls.into_iter().map(|c| format!("{c}(...) changes it")));
        });
    });
    out.extend(inner);
    Ok(out)
}

/// `code` without the indentation all its lines share, as in a block inside a list item.
fn dedent(code: &str) -> String {
    let indent = code
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.len() - l.trim_start().len())
        .min()
        .unwrap_or(0);
    code.lines()
        .map(|l| l.get(indent..).unwrap_or(""))
        .collect::<Vec<_>>()
        .join(
            "
",
        )
}

/// The Starlark code of oughta's own rigs, its examples and its docs: each `.star` file, and each
/// ```python block of a Markdown page, by where it is.
fn starlark_code() -> Vec<(String, String)> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<(String, String)>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if path.is_dir() {
                if name != "target" && name != "state" {
                    walk(root, &path, out);
                }
                continue;
            }
            let shown = crate::project::slash_relative(&path, root);
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            if name.ends_with(".star") {
                out.push((shown, text));
            } else if name.ends_with(".md") {
                for (n, block) in text.split("```python\n").skip(1).enumerate() {
                    let code = block.split("```").next().unwrap();
                    out.push((format!("{shown} (python block {})", n + 1), dedent(code)));
                }
            }
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut out = Vec::new();
    for dir in [".oughta/rigs", ".oughta/shared", "examples", "docs"] {
        walk(root, &root.join(dir), &mut out);
    }
    let readme = std::fs::read_to_string(root.join("README.md")).unwrap();
    for (n, block) in readme.split("```python\n").skip(1).enumerate() {
        let code = block.split("```").next().unwrap();
        out.push((format!("README.md (python block {})", n + 1), dedent(code)));
    }
    out
}

#[test]
fn upper_case_only_for_immutable_values() {
    let code = starlark_code();
    assert!(code.len() > 600, "only {} files and blocks", code.len());
    let mut wrong = Vec::new();
    let mut unparsed = Vec::new();
    for (place, text) in &code {
        // A docs block may be a fragment (`...` for a body): checked line by line instead.
        let text = text.replace("\r\n", "\n");
        match problems(&text) {
            Ok(found) => wrong.extend(found.into_iter().map(|p| format!("{place}: {p}"))),
            Err(_) if place.contains("python block") => {
                let fixed = text
                    .replace(": ...", ": pass")
                    .replace("    ...", "    pass");
                match problems(&fixed) {
                    Ok(found) => wrong.extend(found.into_iter().map(|p| format!("{place}: {p}"))),
                    Err(e) => unparsed.push(format!("{place}: {e}")),
                }
            }
            Err(e) => unparsed.push(format!("{place}: {e}")),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(
        unparsed.is_empty(),
        "not Starlark:\n{}",
        unparsed.join("\n")
    );
    // The check refuses what the rule refuses, and allows what it allows.
    for bad in [
        "CASES = []\nCASES.append(1)\n",
        "LIMIT = 1\nLIMIT = 2\n",
        "def f() -> int:\n    TOTAL = 0\n    return TOTAL\n",
        "def f() -> int:\n    for N in [1]:\n        pass\n    return 0\n",
        "SEEN = {}\ndef f() -> None:\n    SEEN[\"a\"] = 1\n",
        "COUNT = 0\ndef f() -> None:\n    COUNT += 1\n",
        "SEEN = {\"a\": 1}\nSEEN.popitem()\n",
    ] {
        assert!(!problems(bad).unwrap().is_empty(), "passed:\n{bad}");
    }
    let good = "LIMIT = 100\nCASES = [(1, Verdict.Pass)]\ndef f(HOST: str) -> int:\n    limit = LIMIT\n    return limit\n";
    assert_eq!(problems(good).unwrap(), Vec::<String>::new());
}
