use crate::helpers::rig_checks::*;

#[test]
fn load_rig_name_wording() {
    for name in ["t", "nope"] {
        assert_broken(
            "always",
            &format!(
                "load(\"rig:{name}\", \"probe\")\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n"
            ),
            &format!(
                ".oughta/rigs/x/rig.star:1: load(\"rig:{name}\"): `{name}` is not a concrete ought in the spec"
            ),
        );
    }
}
