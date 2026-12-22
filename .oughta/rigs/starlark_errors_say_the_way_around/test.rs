use crate::helpers::rig_runtime::*;

#[test]
fn starlark_errors_say_the_way_around() {
    let rig = |body: &str| {
        format!(
            "{ANY_OF}def probe(ctx: ProbeContext) -> Verdict:\n{body}\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
        )
    };
    assert_broken(
        "always",
        &rig("    x: tuple[str, int] = (\"a\", 1)\n    return Verdict.Fail(x[0])"),
        "`tuple[]` is implemented only for `tuple[T, ...]`; write a fixed-length tuple type as `(str, int)`, or use a record",
    );
    // The way it gives works.
    let dir = crate::common::setup(
        "always",
        &rig("    x: (str, int) = (\"a\", 1)\n    return Verdict.Fail(x[0])"),
    );
    assert_eq!(
        verdict(dir.path(), &[]),
        ("FAIL".to_string(), "a".to_string())
    );
    for format in ["%5d", "%.2f", "%-3s"] {
        assert_error(
            &rig(&format!(
                "    return Verdict.Fail(\"{format}\" % any_of(3))"
            )),
            "Unsupported format character: ",
        );
        assert_error(
            &rig(&format!(
                "    return Verdict.Fail(\"{format}\" % any_of(3))"
            )),
            "; `%` takes no width or precision: build the text yourself",
        );
    }
}
