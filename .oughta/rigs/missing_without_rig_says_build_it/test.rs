use crate::helpers::run_behaviors::*;

#[test]
fn missing_without_rig_says_build_it() {
    let dir = project(&spec(&[("x", "always")], ""), &[]);
    let p = dir.path();
    for args in [
        &["run", "--drift", "MISSING", "--skip-cue"][..],
        &["drill", "--drift", "MISSING"][..],
    ] {
        let o = go(p, args);
        assert_eq!(o.code, 1, "{args:?}");
        let (line, after) = line_of(&o.stdout, "!", "MISSING", "x");
        assert_eq!(line, "! MISSING  x  not locked yet");
        assert_eq!(
            after[0],
            "           E0201: x is MISSING: it has no rig yet. Build .oughta/rigs/x/rig.star, then run: oughta lock x"
        );
        assert!(!o.stdout.contains("anyway"), "{}", o.stdout);
        let (_, v) = json(p, args);
        assert_eq!(row(&v, "x")["result"], "not_run");
    }
    assert!(!p.join(".oughta/rigs/x").exists(), "nothing read");
}
