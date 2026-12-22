use crate::common;
use crate::helpers::rig_runtime::*;
use common::setup;

#[test]
fn rig_globals() {
    let dir = setup(
        "always",
        "Pair = record(a = int, b = field(int, default = 2))\n\ndef show(v: typing.Any) -> str:\n    return str(v)\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    print(\"printed\")\n    p = Pair(a = 1)\n    j = json.encode({\"a\": json.decode(\"[1]\")[0]})\n    y = yaml.decode(\"[2]\")[0]\n    c = csv.decode(\"3\")[0][0]\n    return Verdict.Fail(\"%d %d %s %s %d %s\" % (p.a, p.b, show(1), j, y, c))\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
    );
    let r = row(dir.path(), "run", &[], &[]);
    assert_eq!(r["reason"], "1 2 1 {\"a\":1} 2 3");
    assert_eq!(r["output"], "printed\n");
    for missing in ["struct(a = 1)", "enum(\"a\", \"b\")", "partial(str, 1)"] {
        assert_broken(
            "always",
            &format!(
                "def probe(ctx: ProbeContext) -> Verdict:\n    v = {missing}\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
            ),
            "not found",
        );
    }
}
