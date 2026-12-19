use crate::common;
use crate::helpers::drill::*;
use common::{lock, oughta, read, write};

#[test]
fn drill_probes_see_no_store_or_previous_reading() {
    // The probe keeps 7; each drill case looks for state, then writes 99.
    let rig = "def probe(ctx: ProbeContext[int]) -> Verdict:
    n = ctx.read_store()
    ctx.write_store(7)
    if n == None or n == 7:
        return Verdict.Pass
    return Verdict.Fail(\"read %d\" % n)

def case(ctx: ProbeContext[int], param: int) -> Verdict:
    saw = ctx.read_store() != None or ctx.previous_reading != None
    ctx.write_store(99)
    if not saw and param == 1:
        return Verdict.Pass
    return Verdict.Fail(\"saw state\")

def main() -> Rig:
    return Rig().set_probe(probe).set_drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail), (1, Verdict.Pass)])
";
    let dir = project_with(rig);
    let p = dir.path();
    assert_eq!(lock(p, &["x"]).0, 0);
    oughta(p).arg("run").assert().success();
    let store = ".oughta/rigs/x/state/store.json";
    // The stored value, not the file's text: its hashes can hold any digits.
    let stored = || -> serde_json::Value {
        serde_json::from_str::<serde_json::Value>(&read(p, store)).unwrap()["value"].clone()
    };
    assert_eq!(stored(), 7);
    let (code, out) = drill(p, &[]);
    assert_eq!(code, 0, "{out}");
    // The drill's writes are discarded: the next reading reads 7.
    assert_eq!(stored(), 7, "{}", read(p, store));
    oughta(p).arg("run").assert().success();
    // Lock's drill cases too.
    write(
        p,
        ".oughta/rigs/x/rig.star",
        &format!(
            "{rig}# edited
"
        ),
    );
    let (code, out) = lock(p, &["x"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(stored(), 7, "{}", read(p, store));
}
