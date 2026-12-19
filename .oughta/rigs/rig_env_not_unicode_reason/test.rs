use crate::common;
use crate::helpers::rig_behaviors::*;
use common::{oughta, read, setup};
use serde_json::Value;

#[test]
fn rig_env_not_unicode_reason() {
    #[cfg(unix)]
    let bad = {
        use std::os::unix::ffi::OsStringExt;
        std::ffi::OsString::from_vec(vec![b'a', 0xff])
    };
    #[cfg(windows)]
    let bad = {
        use std::os::windows::ffi::OsStringExt;
        std::ffi::OsString::from_wide(&[u16::from(b'a'), 0xd800])
    };
    // Required or not, the function isn't called with a value it can't hold.
    for params in [", OUGHTA_BAD: str", ", OUGHTA_BAD: str = \"default\""] {
        let dir = setup(
            "always",
            &probe_rig(
                params,
                "    print(\"the probe ran\")\n    return Verdict.Pass",
            ),
        );
        let p = dir.path();
        let out = oughta(p)
            .args(["run", "x", "--format", "json"])
            .env("OUGHTA_BAD", &bad)
            .output()
            .unwrap();
        let v: Value = serde_json::from_slice(&out.stdout).unwrap();
        let r = &v["oughts"][0];
        assert_eq!(r["verdict"], "ERROR", "{params}: {r}");
        assert_eq!(
            r["reason"], "environment variable OUGHTA_BAD is not valid Unicode",
            "{params}"
        );
        assert!(!read(p, ".oughta/rigs/x/state/last.output").contains("the probe ran"));
    }
}
